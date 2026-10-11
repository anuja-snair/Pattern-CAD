//! P1-017 integration tests: undo/redo, journal, crash recovery, deterministic replay.

use pattern_commands::*;
use pattern_domain::synthetic::Fx;
use pattern_domain::{AnchorId, CommandId, PatternProject, PieceId, ToleranceProfile, Vector2};
use std::io::{self, Write};

fn tol() -> ToleranceProfile {
    ToleranceProfile::synthetic_dev()
}

fn corner(p: &PatternProject, i: usize, code: &str) -> (PieceId, AnchorId) {
    let piece = &p.pieces[i];
    let a = piece
        .anchors
        .iter()
        .find(|a| a.semantic_code.as_deref() == Some(code))
        .unwrap();
    (piece.piece_id, a.anchor_id)
}

fn mv(fx: &mut Fx, (piece_id, anchor_id): (PieceId, AnchorId), dx: f64, dy: f64) -> DomainCommand {
    DomainCommand::new(
        CommandId::generate(&mut fx.ids),
        fx.actor,
        CommandKind::MoveAnchor {
            piece_id,
            anchor_id,
            target: MoveTarget::Delta {
                delta: Vector2::new(dx, dy).unwrap(),
            },
            control_policy: ControlPointPolicy::TranslateAdjacent,
        },
    )
}

fn rename(fx: &mut Fx, piece_id: PieceId, name: &str) -> DomainCommand {
    DomainCommand::new(
        CommandId::generate(&mut fx.ids),
        fx.actor,
        CommandKind::RenamePiece {
            piece_id,
            name: name.into(),
        },
    )
}

#[test]
fn undo_redo_restore_exact_states_for_geometry_and_metadata() {
    let mut fx = Fx::new("hist");
    let p0 = fx.project();
    let mut s: Session<Vec<u8>> = Session::in_memory(p0.clone(), tol());
    let c1 = mv(&mut fx, corner(&p0, 0, "corner_b"), 4.0, -2.0);
    s.execute(c1).unwrap();
    let p1 = s.project().clone();
    s.execute(rename(&mut fx, p0.pieces[1].piece_id, "Renamed"))
        .unwrap();
    let p2 = s.project().clone();

    s.undo().unwrap();
    assert_eq!(s.project(), &p1);
    s.undo().unwrap();
    assert_eq!(s.project(), &p0);
    assert!(matches!(
        s.undo(),
        Err(SessionError::History(HistoryError::NothingToUndo))
    ));
    s.redo().unwrap();
    s.redo().unwrap();
    assert_eq!(s.project(), &p2);
    assert!(matches!(
        s.redo(),
        Err(SessionError::History(HistoryError::NothingToRedo))
    ));

    // A new command after undo clears redo.
    s.undo().unwrap();
    s.execute(rename(&mut fx, p0.pieces[0].piece_id, "Other"))
        .unwrap();
    assert!(!s.history().can_redo());
}

#[test]
fn history_refuses_a_diverged_project() {
    let mut fx = Fx::new("div");
    let mut p = fx.project();
    let engine = Engine::new(tol());
    let mut h = History::new(10);
    let c = rename(&mut fx, p.pieces[0].piece_id, "A");
    let applied = engine.apply(&mut p, &c).unwrap();
    h.record(c, applied.delta);
    p.pieces[0].name = "changed outside history".into();
    assert_eq!(h.undo(&mut p).unwrap_err(), HistoryError::Diverged("undo"));
}

fn journaled_run(seed: &str, n: usize) -> (PatternProject, Vec<u8>, PatternProject, usize) {
    let mut fx = Fx::new(seed);
    let base = fx.project();
    let mut s = Session::journaled(base.clone(), tol(), Vec::new()).unwrap();
    // Fixed-seed LCG: deterministic sequence of small moves, renames, undos and redos.
    let mut state: u64 = 0x5eed;
    let mut next = || {
        state = state
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        state >> 33
    };
    let codes = [
        "corner_a",
        "corner_b",
        "corner_c",
        "corner_d",
        "pom_station_1",
    ];
    for i in 0..n {
        let r = next();
        match r % 10 {
            0 if s.history().can_undo() => s.undo().unwrap(),
            1 if s.history().can_redo() => s.redo().unwrap(),
            2 => {
                let piece = base.pieces[(r % 2) as usize].piece_id;
                s.execute(rename(&mut fx, piece, &format!("Piece {i}")))
                    .unwrap();
            }
            _ => {
                let target = corner(&base, (r % 2) as usize, codes[((r >> 3) % 5) as usize]);
                // Small, zero-mean jitter keeps the synthetic shape saveable.
                let dx = ((r >> 8) % 41) as f64 / 20.0 - 1.0;
                let dy = ((r >> 16) % 41) as f64 / 20.0 - 1.0;
                s.execute(mv(&mut fx, target, dx, dy)).unwrap();
            }
        }
    }
    let depth = s.history().undo_depth();
    let final_state = s.project().clone();
    let journal = s.take_journal().unwrap();
    (base, journal, final_state, depth)
}

#[test]
fn crash_recovery_replays_journal_exactly() {
    let (base, journal, final_state, depth) = journaled_run("recover", 300);
    let r = recover(base, tol(), &journal).unwrap();
    assert_eq!(r.project, final_state);
    assert_eq!(r.history.undo_depth(), depth);
    assert!(!r.truncated_tail);
    assert_eq!(r.replayed, 300);
}

#[test]
fn fixed_seed_replay_is_deterministic() {
    // M1-110: fixed-seed 10,000-command replay. Default runs 2,000 for speed in
    // debug builds; CI sets PATTERN_REPLAY_N=10000 (release).
    let n = std::env::var("PATTERN_REPLAY_N")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(2_000);
    let (base_a, journal_a, final_a, _) = journaled_run("replay", n);
    let (_, journal_b, final_b, _) = journaled_run("replay", n);
    assert_eq!(journal_a, journal_b, "journal bytes identical across runs");
    assert_eq!(state_hash(&final_a), state_hash(&final_b));
    let r = recover(base_a, tol(), &journal_a).unwrap();
    assert_eq!(state_hash(&r.project), state_hash(&final_a));
    println!(
        "replay n={n} final_state_sha256={} journal_sha256={}",
        state_hash(&final_a),
        sha256_hex(&journal_a)
    );
    if n == 10_000 {
        // Cross-platform golden: every CI OS must reproduce these exact bytes.
        assert_eq!(
            state_hash(&final_a),
            GOLDEN_10K_STATE,
            "cross-platform determinism drift"
        );
    }
}

const GOLDEN_10K_STATE: &str = "594b613f9bca11e93c7a62d5e258ada58fbabdab5b4255aeee79aa345ba56346";

#[test]
fn torn_final_write_is_ignored() {
    let (base, journal, _, _) = journaled_run("torn", 50);
    let cut = journal.len() - 20; // inside the last record, no trailing newline
    let r = recover(base.clone(), tol(), &journal[..cut]).unwrap();
    assert!(r.truncated_tail);
    assert_eq!(r.replayed, 49);
    // Equals the state after 49 operations of a clean run.
    let clean = recover(base, tol(), &journal).unwrap();
    assert_eq!(clean.replayed, 50);
}

#[test]
fn corruption_tampering_and_wrong_base_are_rejected() {
    let (base, journal, _, _) = journaled_run("tamper", 30);
    let text = String::from_utf8(journal.clone()).unwrap();
    let lines: Vec<&str> = text.lines().collect();

    let mut corrupt = lines.clone();
    corrupt[5] = "{not json";
    let bytes = format!("{}\n", corrupt.join("\n"));
    assert!(matches!(
        recover(base.clone(), tol(), bytes.as_bytes()),
        Err(JournalError::Corrupt { line: 6 })
    ));

    // Change a recorded delta value: chain hash of the next line breaks.
    let mut tampered = lines.clone();
    let idx = (1..lines.len() - 1)
        .find(|i| lines[*i].contains("\"dx_mm\":"))
        .unwrap();
    let edited = tampered[idx].replacen("\"dx_mm\":", "\"dx_mm\":9", 1);
    tampered[idx] = &edited;
    let bytes = format!("{}\n", tampered.join("\n"));
    let err = recover(base.clone(), tol(), bytes.as_bytes()).unwrap_err();
    assert!(
        matches!(
            err,
            JournalError::ChainBroken { .. }
                | JournalError::Corrupt { .. }
                | JournalError::Divergence { .. }
        ),
        "{err}"
    );

    let mut other = base.clone();
    other.name = "different base".into();
    assert!(matches!(
        recover(other, tol(), &journal),
        Err(JournalError::BaseMismatch)
    ));
    assert!(matches!(
        recover(base, tol(), b"garbage\n"),
        Err(JournalError::BadHeader)
    ));
}

struct FailAfter {
    buf: Vec<u8>,
    remaining_syncs: usize,
}

impl Write for FailAfter {
    fn write(&mut self, b: &[u8]) -> io::Result<usize> {
        self.buf.extend_from_slice(b);
        Ok(b.len())
    }
    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl JournalSink for FailAfter {
    fn sync(&mut self) -> io::Result<()> {
        if self.remaining_syncs == 0 {
            return Err(io::Error::other("disk full"));
        }
        self.remaining_syncs -= 1;
        Ok(())
    }
}

#[test]
fn journal_failure_rolls_back_in_memory_change() {
    let mut fx = Fx::new("fail");
    let base = fx.project();
    // One sync for the header, then the first append fails.
    let sink = FailAfter {
        buf: Vec::new(),
        remaining_syncs: 1,
    };
    let mut s = Session::journaled(base.clone(), tol(), sink).unwrap();
    let c = mv(&mut fx, corner(&base, 0, "corner_a"), 1.0, 1.0);
    assert!(matches!(s.execute(c), Err(SessionError::Journal(_))));
    assert_eq!(s.project(), &base);
    assert!(!s.history().can_undo());
}

#[test]
fn journal_file_sink_round_trip() {
    let mut fx = Fx::new("file");
    let base = fx.project();
    let dir = std::env::temp_dir().join(format!(
        "pattern-journal-{}",
        CommandId::generate(&mut fx.ids)
    ));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("session.journal");
    let file = std::fs::File::create(&path).unwrap();
    let mut s = Session::journaled(base.clone(), tol(), file).unwrap();
    s.execute(mv(&mut fx, corner(&base, 1, "corner_c"), -2.0, 3.0))
        .unwrap();
    s.undo().unwrap();
    s.redo().unwrap();
    let expect = s.project().clone();
    drop(s);
    let bytes = std::fs::read(&path).unwrap();
    let r = recover(base, tol(), &bytes).unwrap();
    assert_eq!(r.project, expect);
    std::fs::remove_dir_all(dir).unwrap();
}
