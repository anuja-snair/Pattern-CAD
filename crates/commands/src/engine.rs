//! Atomic transaction engine.
//!
//! ## Anchor-remapping contract (P1-016; FND-040 "Commands define anchor
//! remapping after split/join/topology change")
//!
//! Every command reports an [`AnchorRemap`]:
//! * Topology-preserving commands (`move_anchor`, `rename_piece`) keep every
//!   anchor, segment, feature and annotation ID. `invalidated_anchors` is empty.
//! * Features/annotations attached by `segment_parameter` keep their parameter
//!   `t`; when an attached segment changes shape their absolute position moves
//!   with it. They are listed in `reparameterised` so the UI can highlight them.
//! * Future topology-changing commands (split, join, delete) must list every
//!   invalidated anchor and either remap or reject dependent features; silently
//!   dangling references are impossible because the saveable gate re-checks
//!   integrity.

use crate::command::{
    CommandKind, ControlPointPolicy, DomainCommand, MoveTarget, COMMAND_SCHEMA_VERSION,
    MAX_BATCH_COMMANDS,
};
use crate::event::DomainEvent;
use pattern_domain::{
    AnchorId, AnchorRef, PatternPiece, PatternProject, PieceId, SegmentGeometry, ToleranceProfile,
};
use pattern_validation::{validate_project, Finding, ValidationLevel};
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum CommandError {
    #[error("unsupported command schema_version '{0}'")]
    SchemaVersion(String),
    #[error("unknown piece {0}")]
    UnknownPiece(PieceId),
    #[error("unknown anchor {0}")]
    UnknownAnchor(String),
    #[error("invalid argument: {0}")]
    InvalidArgument(String),
    #[error("batch exceeds {MAX_BATCH_COMMANDS} commands or nests batches")]
    BatchTooLarge,
    /// The resulting state would not be saveable; nothing was changed.
    #[error("transaction rejected: {}", .0.first().map(|f| f.message.as_str()).unwrap_or("invalid state"))]
    Rejected(Vec<Finding>),
}

/// Snapshot of the pieces a transaction touched, before and after.
#[derive(Debug, Clone, PartialEq)]
pub struct PieceDelta {
    pub before: Vec<PatternPiece>,
    pub after: Vec<PatternPiece>,
}

/// Identity consequences of a transaction (see module docs).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct AnchorRemap {
    pub invalidated_anchors: Vec<AnchorId>,
    /// Features/annotations whose `segment_parameter` attachment moved with a reshaped segment.
    pub reparameterised: Vec<String>,
}

/// Result of a committed (or previewed) transaction.
#[derive(Debug, Clone, PartialEq)]
pub struct Applied {
    pub events: Vec<DomainEvent>,
    /// Non-blocking findings at `editing` level (e.g. self-intersection mid-edit).
    pub findings: Vec<Finding>,
    pub delta: PieceDelta,
    pub remap: AnchorRemap,
}

/// Executes commands against a project with an explicit tolerance profile.
#[derive(Debug, Clone)]
pub struct Engine {
    tol: ToleranceProfile,
}

pub(crate) struct Ctx<'a> {
    pub project: &'a mut PatternProject,
    pub command: &'a DomainCommand,
    pub tol: &'a ToleranceProfile,
    pub remap: AnchorRemap,
    pub events: Vec<DomainEvent>,
    pub before: BTreeMap<PieceId, PatternPiece>,
}

impl Ctx<'_> {
    /// Mutable access to a piece, recording its pre-transaction state once.
    pub fn piece_mut(&mut self, id: PieceId) -> Result<&mut PatternPiece, CommandError> {
        if !self.before.contains_key(&id) {
            let snapshot = self
                .project
                .piece(id)
                .ok_or(CommandError::UnknownPiece(id))?
                .clone();
            self.before.insert(id, snapshot);
        }
        self.project
            .piece_mut(id)
            .ok_or(CommandError::UnknownPiece(id))
    }
}

fn apply_kind(ctx: &mut Ctx<'_>, kind: &CommandKind, depth: usize) -> Result<(), CommandError> {
    match kind {
        CommandKind::RenamePiece { piece_id, name } => {
            let trimmed = name.trim();
            if trimmed.is_empty() || trimmed.len() > 200 {
                return Err(CommandError::InvalidArgument(
                    "name must be 1..=200 characters".into(),
                ));
            }
            let command_id = ctx.command.command_id;
            let piece = ctx.piece_mut(*piece_id)?;
            piece.name = trimmed.to_owned();
            ctx.events.push(DomainEvent {
                event_type: "piece.renamed",
                command_id,
                piece_id: Some(*piece_id),
                affected_ids: vec![piece_id.to_string()],
            });
            Ok(())
        }
        CommandKind::MoveAnchor {
            piece_id,
            anchor_id,
            target,
            control_policy,
        } => move_anchor(ctx, *piece_id, *anchor_id, *target, *control_policy),
        CommandKind::Batch { commands } => {
            if depth > 0 || commands.len() > MAX_BATCH_COMMANDS {
                return Err(CommandError::BatchTooLarge);
            }
            for c in commands {
                apply_kind(ctx, c, depth + 1)?;
            }
            Ok(())
        }
    }
}

fn move_anchor(
    ctx: &mut Ctx<'_>,
    piece_id: PieceId,
    anchor_id: AnchorId,
    target: MoveTarget,
    policy: ControlPointPolicy,
) -> Result<(), CommandError> {
    let tol = ctx.tol.clone();
    let command_id = ctx.command.command_id;
    let piece = ctx.piece_mut(piece_id)?;
    let old = piece
        .anchor(anchor_id)
        .ok_or_else(|| CommandError::UnknownAnchor(anchor_id.to_string()))?
        .position;
    let new = match target {
        MoveTarget::Absolute { position } => position,
        MoveTarget::Delta { delta } => old
            .translate(delta)
            .map_err(|e| CommandError::InvalidArgument(e.to_string()))?,
    };
    if !tol.within_coordinate_budget(&new) {
        return Err(CommandError::InvalidArgument(
            "target is outside the tolerance profile coordinate budget".into(),
        ));
    }
    let delta = old.vector_to(&new);
    piece.anchor_mut(anchor_id).expect("checked above").position = new;

    let mut attached = Vec::new();
    for seg in piece.segments.iter_mut() {
        let (is_start, is_end) = (seg.start_anchor == anchor_id, seg.end_anchor == anchor_id);
        if !(is_start || is_end) {
            continue;
        }
        attached.push(seg.segment_id);
        if let (
            ControlPointPolicy::TranslateAdjacent,
            SegmentGeometry::CubicBezier {
                control_1,
                control_2,
            },
        ) = (policy, &mut seg.geometry)
        {
            let shift = |p: &mut pattern_domain::Point2| -> Result<(), CommandError> {
                *p = p
                    .translate(delta)
                    .map_err(|e| CommandError::InvalidArgument(e.to_string()))?;
                if tol.within_coordinate_budget(p) {
                    Ok(())
                } else {
                    Err(CommandError::InvalidArgument(
                        "control point leaves coordinate budget".into(),
                    ))
                }
            };
            if is_start {
                shift(control_1)?;
            }
            if is_end {
                shift(control_2)?;
            }
        }
    }
    let mut reparam: Vec<String> = Vec::new();
    let on_attached = |r: &AnchorRef| matches!(r, AnchorRef::SegmentParameter { segment_id, .. } if attached.contains(segment_id));
    reparam.extend(
        piece
            .features
            .iter()
            .filter(|f| on_attached(&f.anchor))
            .map(|f| f.feature_id.to_string()),
    );
    reparam.extend(
        piece
            .annotations
            .iter()
            .filter(|a| on_attached(&a.placement))
            .map(|a| a.annotation_id.to_string()),
    );
    let mut affected = vec![anchor_id.to_string()];
    affected.extend(attached.iter().map(ToString::to_string));
    ctx.remap.reparameterised.extend(reparam);
    ctx.events.push(DomainEvent {
        event_type: "anchor.moved",
        command_id,
        piece_id: Some(piece_id),
        affected_ids: affected,
    });
    Ok(())
}

impl Engine {
    pub fn new(tol: ToleranceProfile) -> Self {
        Self { tol }
    }

    pub fn tolerance(&self) -> &ToleranceProfile {
        &self.tol
    }

    /// Apply to a disposable copy; never mutates `project`. Use for interactive
    /// previews: the returned state must not be persisted.
    pub fn preview(
        &self,
        project: &PatternProject,
        cmd: &DomainCommand,
    ) -> Result<(PatternProject, Applied), CommandError> {
        let mut work = project.clone();
        let applied = self.run(&mut work, cmd)?;
        Ok((work, applied))
    }

    /// Validate the complete transaction and commit atomically. On error the
    /// project is left exactly as it was.
    pub fn apply(
        &self,
        project: &mut PatternProject,
        cmd: &DomainCommand,
    ) -> Result<Applied, CommandError> {
        let (next, applied) = self.preview(project, cmd)?;
        *project = next;
        Ok(applied)
    }

    fn run(&self, work: &mut PatternProject, cmd: &DomainCommand) -> Result<Applied, CommandError> {
        if cmd.schema_version != COMMAND_SCHEMA_VERSION {
            return Err(CommandError::SchemaVersion(cmd.schema_version.clone()));
        }
        let mut ctx = Ctx {
            project: work,
            command: cmd,
            tol: &self.tol,
            remap: AnchorRemap::default(),
            events: Vec::new(),
            before: BTreeMap::new(),
        };
        apply_kind(&mut ctx, &cmd.kind, 0)?;
        let Ctx {
            project,
            events,
            before,
            mut remap,
            ..
        } = ctx;
        remap.reparameterised.sort();
        remap.reparameterised.dedup();
        // Gate: the whole result must be saveable.
        let report = validate_project(project, &self.tol);
        let blocking: Vec<Finding> = report
            .blocking(ValidationLevel::Saveable)
            .cloned()
            .collect();
        if !blocking.is_empty() {
            return Err(CommandError::Rejected(blocking));
        }
        let touched: Vec<PieceId> = before.keys().copied().collect();
        let findings = report
            .findings
            .into_iter()
            .filter(|f| {
                f.piece_id
                    .as_ref()
                    .is_some_and(|p| touched.iter().any(|t| &t.to_string() == p))
            })
            .collect();
        let after = touched
            .iter()
            .map(|id| project.piece(*id).expect("touched piece exists").clone())
            .collect();
        Ok(Applied {
            events,
            findings,
            delta: PieceDelta {
                before: before.into_values().collect(),
                after,
            },
            remap,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pattern_domain::synthetic::Fx;
    use pattern_domain::{ActorId, CommandId};

    fn setup() -> (Fx, PatternProject, Engine) {
        let mut fx = Fx::new("cmd");
        let p = fx.project();
        (fx, p, Engine::new(ToleranceProfile::synthetic_dev()))
    }

    fn cmd(fx: &mut Fx, kind: CommandKind) -> DomainCommand {
        DomainCommand::new(CommandId::generate(&mut fx.ids), fx.actor, kind)
    }

    #[test]
    fn rename_applies_and_emits_event_without_payload() {
        let (mut fx, mut p, e) = setup();
        let id = p.pieces[0].piece_id;
        let old = p.pieces[0].name.clone();
        let c = cmd(
            &mut fx,
            CommandKind::RenamePiece {
                piece_id: id,
                name: "  Front panel ".into(),
            },
        );
        let a = e.apply(&mut p, &c).unwrap();
        assert_eq!(p.piece(id).unwrap().name, "Front panel");
        assert_eq!(a.events.len(), 1);
        assert_eq!(a.events[0].event_type, "piece.renamed");
        assert!(!serde_json::to_string(&a.events)
            .unwrap()
            .contains("Front panel"));
        assert_eq!(a.delta.before[0].name, old);
        assert_eq!(a.delta.after[0].name, "Front panel");
    }

    #[test]
    fn failing_batch_is_atomic() {
        let (mut fx, mut p, e) = setup();
        let original = p.clone();
        let ghost = PieceId::generate(&mut fx.ids);
        let c = cmd(
            &mut fx,
            CommandKind::Batch {
                commands: vec![
                    CommandKind::RenamePiece {
                        piece_id: original.pieces[0].piece_id,
                        name: "changed".into(),
                    },
                    CommandKind::RenamePiece {
                        piece_id: ghost,
                        name: "x".into(),
                    },
                ],
            },
        );
        assert_eq!(e.apply(&mut p, &c), Err(CommandError::UnknownPiece(ghost)));
        assert_eq!(p, original, "no partial state after failure");
    }

    #[test]
    fn multi_piece_batch_commits_together() {
        let (mut fx, mut p, e) = setup();
        let (a, b) = (p.pieces[0].piece_id, p.pieces[1].piece_id);
        let c = cmd(
            &mut fx,
            CommandKind::Batch {
                commands: vec![
                    CommandKind::RenamePiece {
                        piece_id: a,
                        name: "A".into(),
                    },
                    CommandKind::RenamePiece {
                        piece_id: b,
                        name: "B".into(),
                    },
                ],
            },
        );
        let applied = e.apply(&mut p, &c).unwrap();
        assert_eq!(applied.delta.before.len(), 2);
        assert_eq!(
            (
                p.piece(a).unwrap().name.as_str(),
                p.piece(b).unwrap().name.as_str()
            ),
            ("A", "B")
        );
    }

    #[test]
    fn nested_batch_and_bad_args_rejected() {
        let (mut fx, mut p, e) = setup();
        let nested = cmd(
            &mut fx,
            CommandKind::Batch {
                commands: vec![CommandKind::Batch { commands: vec![] }],
            },
        );
        assert_eq!(e.apply(&mut p, &nested), Err(CommandError::BatchTooLarge));
        let id = p.pieces[0].piece_id;
        let blank = cmd(
            &mut fx,
            CommandKind::RenamePiece {
                piece_id: id,
                name: "   ".into(),
            },
        );
        assert!(matches!(
            e.apply(&mut p, &blank),
            Err(CommandError::InvalidArgument(_))
        ));
    }

    #[test]
    fn preview_never_mutates() {
        let (mut fx, p, e) = setup();
        let id = p.pieces[0].piece_id;
        let c = cmd(
            &mut fx,
            CommandKind::RenamePiece {
                piece_id: id,
                name: "Preview".into(),
            },
        );
        let before = p.clone();
        let (shadow, _) = e.preview(&p, &c).unwrap();
        assert_eq!(shadow.piece(id).unwrap().name, "Preview");
        assert_eq!(p, before);
    }

    #[test]
    fn schema_version_and_unknown_operations_rejected() {
        let (mut fx, mut p, e) = setup();
        let mut c = cmd(&mut fx, CommandKind::Batch { commands: vec![] });
        c.schema_version = "command/9".into();
        assert!(matches!(
            e.apply(&mut p, &c),
            Err(CommandError::SchemaVersion(_))
        ));
        let json = format!(
            r#"{{"command_id":"{}","schema_version":"command/0.1","issued_by":"{}","kind":{{"type":"geometry_script","code":"x=1"}}}}"#,
            CommandId::generate(&mut fx.ids),
            ActorId::generate(&mut fx.ids)
        );
        assert!(serde_json::from_str::<DomainCommand>(&json).is_err());
    }

    mod move_anchor {
        use super::*;
        use crate::command::{ControlPointPolicy, MoveTarget};
        use pattern_domain::{AnchorId, Point2, SegmentGeometry, Vector2};
        use pattern_geometry::{Curve, V2};

        fn anchor(p: &PatternProject, code: &str) -> (PieceId, AnchorId) {
            let piece = &p.pieces[0];
            let a = piece
                .anchors
                .iter()
                .find(|a| a.semantic_code.as_deref() == Some(code))
                .unwrap();
            (piece.piece_id, a.anchor_id)
        }

        fn mv(
            fx: &mut Fx,
            piece_id: PieceId,
            anchor_id: AnchorId,
            target: MoveTarget,
            pol: ControlPointPolicy,
        ) -> DomainCommand {
            cmd(
                fx,
                CommandKind::MoveAnchor {
                    piece_id,
                    anchor_id,
                    target,
                    control_policy: pol,
                },
            )
        }

        #[test]
        fn absolute_move_updates_shared_segment_ends() {
            let (mut fx, mut p, e) = setup();
            let (pid, aid) = anchor(&p, "corner_b");
            let old = p.piece(pid).unwrap().anchor(aid).unwrap().position;
            let target = Point2::new(old.x() + 10.0, old.y() - 5.0).unwrap();
            let c = mv(
                &mut fx,
                pid,
                aid,
                MoveTarget::Absolute { position: target },
                ControlPointPolicy::Keep,
            );
            let applied = e.apply(&mut p, &c).unwrap();
            let piece = p.piece(pid).unwrap();
            assert_eq!(piece.anchor(aid).unwrap().position, target);
            let touching: Vec<_> = piece
                .segments
                .iter()
                .filter(|s| s.start_anchor == aid || s.end_anchor == aid)
                .collect();
            assert_eq!(touching.len(), 2);
            for s in touching {
                let curve = Curve::from_segment(piece, s).unwrap();
                let end = if s.start_anchor == aid {
                    curve.start()
                } else {
                    curve.end()
                };
                assert_eq!(end, V2::from(target));
            }
            assert_eq!(applied.events[0].event_type, "anchor.moved");
            assert_eq!(applied.events[0].affected_ids.len(), 3);
            assert!(applied.remap.invalidated_anchors.is_empty());
            assert_eq!(
                applied.remap.reparameterised.len(),
                1,
                "notch on the B–C side"
            );
            assert!(applied.findings.is_empty(), "{:?}", applied.findings);
        }

        #[test]
        fn control_policy_translate_vs_keep() {
            let (mut fx, p, e) = setup();
            let (pid, aid) = anchor(&p, "corner_c");
            let delta = Vector2::new(5.0, 7.0).unwrap();
            let controls = |proj: &PatternProject| -> Vec<Point2> {
                proj.piece(pid)
                    .unwrap()
                    .segments
                    .iter()
                    .filter_map(|s| match s.geometry {
                        SegmentGeometry::CubicBezier {
                            control_1,
                            control_2,
                        } => Some([control_1, control_2]),
                        SegmentGeometry::Line => None,
                    })
                    .flatten()
                    .collect()
            };
            let before = controls(&p);
            let keep = mv(
                &mut fx,
                pid,
                aid,
                MoveTarget::Delta { delta },
                ControlPointPolicy::Keep,
            );
            let (kept, _) = e.preview(&p, &keep).unwrap();
            assert_eq!(controls(&kept), before);
            let tr = mv(
                &mut fx,
                pid,
                aid,
                MoveTarget::Delta { delta },
                ControlPointPolicy::TranslateAdjacent,
            );
            let (moved, _) = e.preview(&p, &tr).unwrap();
            let after = controls(&moved);
            // corner_c starts the cubic: control_1 moves by delta, control_2 stays.
            assert_eq!(after[0], before[0].translate(delta).unwrap());
            assert_eq!(after[1], before[1]);
        }

        #[test]
        fn self_intersecting_edit_is_allowed_but_reported() {
            let (mut fx, mut p, e) = setup();
            let (pid, aid) = anchor(&p, "corner_b");
            let c = mv(
                &mut fx,
                pid,
                aid,
                MoveTarget::Absolute {
                    position: Point2::new(-200.0, 900.0).unwrap(),
                },
                ControlPointPolicy::Keep,
            );
            let applied = e.apply(&mut p, &c).unwrap();
            assert!(applied
                .findings
                .iter()
                .any(|f| f.rule_id == "M1.LOOP.SELF_INTERSECTION"));
        }

        #[test]
        fn out_of_budget_or_unknown_anchor_is_rejected_atomically() {
            let (mut fx, mut p, e) = setup();
            let original = p.clone();
            let (pid, aid) = anchor(&p, "corner_a");
            let far = mv(
                &mut fx,
                pid,
                aid,
                MoveTarget::Absolute {
                    position: Point2::new(5.0e5, 0.0).unwrap(),
                },
                ControlPointPolicy::Keep,
            );
            assert!(matches!(
                e.apply(&mut p, &far),
                Err(CommandError::InvalidArgument(_))
            ));
            let ghost = AnchorId::generate(&mut fx.ids);
            let unknown = mv(
                &mut fx,
                pid,
                ghost,
                MoveTarget::Delta {
                    delta: Vector2::new(1.0, 0.0).unwrap(),
                },
                ControlPointPolicy::Keep,
            );
            assert!(matches!(
                e.apply(&mut p, &unknown),
                Err(CommandError::UnknownAnchor(_))
            ));
            assert_eq!(p, original);
        }

        #[test]
        fn named_point_moves_without_segments() {
            let (mut fx, mut p, e) = setup();
            let (pid, aid) = anchor(&p, "pom_station_1");
            let c = mv(
                &mut fx,
                pid,
                aid,
                MoveTarget::Delta {
                    delta: Vector2::new(0.0, 10.0).unwrap(),
                },
                ControlPointPolicy::Keep,
            );
            let applied = e.apply(&mut p, &c).unwrap();
            assert_eq!(applied.events[0].affected_ids, vec![aid.to_string()]);
        }

        #[test]
        fn same_command_same_bytes() {
            let (mut fx, p, e) = setup();
            let (pid, aid) = anchor(&p, "corner_d");
            let c = mv(
                &mut fx,
                pid,
                aid,
                MoveTarget::Delta {
                    delta: Vector2::new(1.25, -3.5).unwrap(),
                },
                ControlPointPolicy::TranslateAdjacent,
            );
            let (a, _) = e.preview(&p, &c).unwrap();
            let (b, _) = e.preview(&p, &c).unwrap();
            assert_eq!(
                serde_json::to_vec(&a).unwrap(),
                serde_json::to_vec(&b).unwrap()
            );
        }
    }

    #[test]
    fn commands_round_trip_as_json() {
        let (mut fx, p, _) = setup();
        let c = cmd(
            &mut fx,
            CommandKind::RenamePiece {
                piece_id: p.pieces[0].piece_id,
                name: "n".into(),
            },
        );
        let back: DomainCommand =
            serde_json::from_str(&serde_json::to_string(&c).unwrap()).unwrap();
        assert_eq!(back, c);
    }
}
