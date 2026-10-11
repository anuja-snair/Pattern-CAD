//! P1-020 E2E: atomic save and crash recovery.
//! FND-150: "a project opens, moves a semantic point, undoes, saves atomically
//! and reopens without drift".

use pattern_commands::{CommandKind, ControlPointPolicy, DomainCommand, MoveTarget};
use pattern_domain::synthetic::Fx;
use pattern_domain::{
    AnchorId, CommandId, PatternProject, PieceId, RevisionId, ToleranceProfile, ToleranceRegistry,
    Vector2,
};
use pattern_pattx::{package_bytes, PackageExtras, WriteOptions};
use pattern_workspace::*;
use std::io::Write;
use std::path::PathBuf;

const T0: &str = "2026-10-11T10:00:00Z";
const T1: &str = "2026-10-11T11:00:00Z";

fn tol() -> ToleranceProfile {
    ToleranceProfile::synthetic_dev()
}

fn reg() -> ToleranceRegistry {
    ToleranceRegistry::with_builtin()
}

struct Env {
    fx: Fx,
    dir: PathBuf,
    path: PathBuf,
}

impl Env {
    fn new(seed: &str) -> Self {
        let mut fx = Fx::new(seed);
        let dir =
            std::env::temp_dir().join(format!("pattern-ws-{}", CommandId::generate(&mut fx.ids)));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("trouser.pattx");
        Self { fx, dir, path }
    }

    fn corner(&self, p: &PatternProject, code: &str) -> (PieceId, AnchorId) {
        let piece = &p.pieces[0];
        let a = piece
            .anchors
            .iter()
            .find(|a| a.semantic_code.as_deref() == Some(code))
            .unwrap();
        (piece.piece_id, a.anchor_id)
    }

    fn mv(&mut self, target: (PieceId, AnchorId), dx: f64, dy: f64) -> DomainCommand {
        DomainCommand::new(
            CommandId::generate(&mut self.fx.ids),
            self.fx.actor,
            CommandKind::MoveAnchor {
                piece_id: target.0,
                anchor_id: target.1,
                target: MoveTarget::Delta {
                    delta: Vector2::new(dx, dy).unwrap(),
                },
                control_policy: ControlPointPolicy::TranslateAdjacent,
            },
        )
    }

    fn files(&self) -> Vec<String> {
        let mut v: Vec<String> = std::fs::read_dir(&self.dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        v.sort();
        v
    }
}

impl Drop for Env {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

#[test]
fn open_move_undo_save_reopen_without_drift() {
    let mut env = Env::new("e2e-1");
    let base = env.fx.project();
    let mut ws = Workspace::create(&env.path, base.clone(), tol(), T0).unwrap();
    let b = env.corner(&base, "corner_b");
    ws.execute(env.mv(b, 3.0, -1.5)).unwrap();
    let moved = ws.project().clone();
    ws.execute(env.mv(b, 50.0, 50.0)).unwrap();
    ws.undo().unwrap();
    assert_eq!(ws.project(), &moved);

    let rev = RevisionId::generate(&mut env.fx.ids);
    let digest = ws.save(rev, T1).unwrap();
    let saved_bytes = std::fs::read(&env.path).unwrap();
    assert_eq!(pattern_pattx::sha256_hex(&saved_bytes), digest);
    drop(ws);

    let (reopened, outcome) = Workspace::open(&env.path, &reg()).unwrap();
    assert_eq!(outcome, RecoveryOutcome::Clean);
    let p = reopened.project();
    assert_eq!(p.revision_id, rev);
    assert_eq!(p.parent_revision_id, Some(base.revision_id));
    // Geometry identical to the pre-save working state (no drift).
    assert_eq!(p.pieces, moved.pieces);
    // Re-packaging the reopened project reproduces the saved bytes exactly.
    let again = package_bytes(
        p,
        &PackageExtras::default(),
        &tol(),
        &WriteOptions {
            created_at: T1.into(),
        },
    )
    .unwrap();
    assert_eq!(again, saved_bytes);
}

#[test]
fn crash_before_save_recovers_all_journaled_work() {
    let mut env = Env::new("e2e-2");
    let base = env.fx.project();
    let mut ws = Workspace::create(&env.path, base.clone(), tol(), T0).unwrap();
    for (code, dx) in [
        ("corner_a", 1.0),
        ("corner_b", -1.0),
        ("corner_c", 0.5),
        ("corner_d", 2.0),
        ("pom_station_1", 4.0),
    ] {
        let target = env.corner(&base, code);
        ws.execute(env.mv(target, dx, 0.25)).unwrap();
    }
    ws.undo().unwrap();
    let expected = ws.project().clone();
    drop(ws); // crash: no save

    let (mut recovered, outcome) = Workspace::open(&env.path, &reg()).unwrap();
    assert_eq!(
        outcome,
        RecoveryOutcome::Replayed {
            operations: 6,
            truncated_tail: false
        }
    );
    assert_eq!(recovered.project(), &expected);
    // Undo history survives recovery: redo the undone move.
    recovered.redo().unwrap();
    // And the journal keeps working after recovery (crash again, recover again).
    let after_redo = recovered.project().clone();
    drop(recovered);
    let (again, outcome) = Workspace::open(&env.path, &reg()).unwrap();
    assert_eq!(
        outcome,
        RecoveryOutcome::Replayed {
            operations: 7,
            truncated_tail: false
        }
    );
    assert_eq!(again.project(), &after_redo);
}

#[test]
fn torn_journal_tail_is_dropped_and_chain_continues() {
    let mut env = Env::new("e2e-3");
    let base = env.fx.project();
    let mut ws = Workspace::create(&env.path, base.clone(), tol(), T0).unwrap();
    let a = env.corner(&base, "corner_a");
    ws.execute(env.mv(a, 1.0, 1.0)).unwrap();
    ws.execute(env.mv(a, 1.0, 1.0)).unwrap();
    let after_two = ws.project().clone();
    drop(ws);
    // Simulate power loss mid-append.
    let jp = journal_path(&env.path);
    std::fs::OpenOptions::new()
        .append(true)
        .open(&jp)
        .unwrap()
        .write_all(br#"{"seq":3,"op":{"op":"und"#)
        .unwrap();

    let (mut ws, outcome) = Workspace::open(&env.path, &reg()).unwrap();
    assert_eq!(
        outcome,
        RecoveryOutcome::Replayed {
            operations: 2,
            truncated_tail: true
        }
    );
    assert_eq!(ws.project(), &after_two);
    ws.execute(env.mv(a, -2.0, 0.0)).unwrap();
    let after_three = ws.project().clone();
    drop(ws);
    let (ws, outcome) = Workspace::open(&env.path, &reg()).unwrap();
    assert_eq!(
        outcome,
        RecoveryOutcome::Replayed {
            operations: 3,
            truncated_tail: false
        }
    );
    assert_eq!(ws.project(), &after_three);
}

#[test]
fn crash_between_package_rename_and_journal_reset_is_recognised() {
    let mut env = Env::new("e2e-4");
    let base = env.fx.project();
    let mut ws = Workspace::create(&env.path, base.clone(), tol(), T0).unwrap();
    let c = env.corner(&base, "corner_c");
    ws.execute(env.mv(c, 2.0, 2.0)).unwrap();
    let working = ws.project().clone();
    let old_journal = std::fs::read(journal_path(&env.path)).unwrap();
    let rev = RevisionId::generate(&mut env.fx.ids);
    ws.save(rev, T1).unwrap();
    drop(ws);
    // Reconstruct the crash window: new package on disk, old journal restored.
    std::fs::write(journal_path(&env.path), &old_journal).unwrap();

    let (ws, outcome) = Workspace::open(&env.path, &reg()).unwrap();
    match outcome {
        RecoveryOutcome::ArchivedStaleJournal { archived_to } => {
            assert_eq!(
                std::fs::read(archived_to).unwrap(),
                old_journal,
                "stale journal preserved, not deleted"
            );
        }
        other => panic!("expected stale-journal archive, got {other:?}"),
    }
    assert_eq!(ws.project().pieces, working.pieces);
    assert_eq!(ws.project().revision_id, rev);
}

#[test]
fn foreign_journal_is_a_conflict_and_nothing_is_touched() {
    let mut env = Env::new("e2e-5");
    let base = env.fx.project();
    drop(Workspace::create(&env.path, base, tol(), T0).unwrap());
    let other = Fx::new("someone-else").project();
    let foreign = pattern_commands::JournalHeader::for_base(&other, tol().reference());
    let line = format!("{}\n", serde_json::to_string(&foreign).unwrap());
    std::fs::write(journal_path(&env.path), &line).unwrap();
    let before = env.files();
    assert!(matches!(
        Workspace::open(&env.path, &reg()),
        Err(WorkspaceError::JournalConflict(_))
    ));
    assert_eq!(env.files(), before);
    assert_eq!(
        std::fs::read_to_string(journal_path(&env.path)).unwrap(),
        line
    );
}

#[test]
fn leftover_temp_from_crashed_save_is_ignored_and_package_intact() {
    let mut env = Env::new("e2e-6");
    let base = env.fx.project();
    drop(Workspace::create(&env.path, base.clone(), tol(), T0).unwrap());
    let good = std::fs::read(&env.path).unwrap();
    std::fs::write(env.dir.join(".trouser.pattx.99999.tmp"), b"half-written").unwrap();
    let (ws, _) = Workspace::open(&env.path, &reg()).unwrap();
    assert_eq!(ws.project(), &base);
    assert_eq!(std::fs::read(&env.path).unwrap(), good);
}

#[test]
fn unsaveable_state_is_not_saved_and_previous_revision_survives() {
    let mut env = Env::new("e2e-7");
    let base = env.fx.project();
    let mut ws = Workspace::create(&env.path, base.clone(), tol(), T0).unwrap();
    let good = std::fs::read(&env.path).unwrap();
    // Reusing the current revision id is refused.
    assert!(matches!(
        ws.save(base.revision_id, T1),
        Err(WorkspaceError::RevisionReused)
    ));
    // An invalid timestamp aborts before anything is written.
    let rev = RevisionId::generate(&mut env.fx.ids);
    assert!(ws.save(rev, "not-a-time").is_err());
    assert_eq!(std::fs::read(&env.path).unwrap(), good);
    assert!(matches!(
        Workspace::create(&env.path, base, tol(), T0),
        Err(WorkspaceError::AlreadyExists(_))
    ));
}

#[test]
fn self_intersecting_edit_saves_as_working_but_reports_not_reviewable() {
    let mut env = Env::new("e2e-8");
    let base = env.fx.project();
    let mut ws = Workspace::create(&env.path, base.clone(), tol(), T0).unwrap();
    let b = env.corner(&base, "corner_b");
    let applied = ws.execute(env.mv(b, -2000.0, 900.0)).unwrap();
    assert!(applied
        .findings
        .iter()
        .any(|f| f.rule_id == "M1.LOOP.SELF_INTERSECTION"));
    let rev = RevisionId::generate(&mut env.fx.ids);
    ws.save(rev, T1).unwrap();
    let opened = pattern_pattx::open_path(&env.path, &Default::default(), &reg()).unwrap();
    assert_eq!(
        opened.report.achieved_level,
        pattern_validation::ValidationLevel::Saveable
    );
}
