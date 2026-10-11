//! Atomic transaction engine.

use crate::command::{CommandKind, DomainCommand, COMMAND_SCHEMA_VERSION, MAX_BATCH_COMMANDS};
use crate::event::DomainEvent;
use pattern_domain::{PatternPiece, PatternProject, PieceId, ToleranceProfile};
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

/// Result of a committed (or previewed) transaction.
#[derive(Debug, Clone, PartialEq)]
pub struct Applied {
    pub events: Vec<DomainEvent>,
    /// Non-blocking findings at `editing` level (e.g. self-intersection mid-edit).
    pub findings: Vec<Finding>,
    pub delta: PieceDelta,
}

/// Executes commands against a project with an explicit tolerance profile.
#[derive(Debug, Clone)]
pub struct Engine {
    tol: ToleranceProfile,
}

pub(crate) struct Ctx<'a> {
    pub project: &'a mut PatternProject,
    pub command: &'a DomainCommand,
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
            events: Vec::new(),
            before: BTreeMap::new(),
        };
        apply_kind(&mut ctx, &cmd.kind, 0)?;
        let Ctx {
            project,
            events,
            before,
            ..
        } = ctx;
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
