//! Editing session: engine + history + optional durable journal, and crash
//! recovery by deterministic replay (P1-017).

use crate::command::DomainCommand;
use crate::engine::{Applied, CommandError, Engine};
use crate::history::{History, HistoryError};
use crate::journal::{
    parse_journal, state_hash, JournalError, JournalHeader, JournalOp, JournalSink, JournalWriter,
};
use pattern_domain::{PatternProject, ToleranceProfile};

pub const DEFAULT_HISTORY_LIMIT: usize = 10_000;

#[derive(Debug, thiserror::Error)]
pub enum SessionError {
    #[error(transparent)]
    Command(#[from] CommandError),
    #[error(transparent)]
    History(#[from] HistoryError),
    #[error(transparent)]
    Journal(#[from] JournalError),
}

pub struct Session<S: JournalSink> {
    project: PatternProject,
    engine: Engine,
    history: History,
    journal: Option<JournalWriter<S>>,
}

impl<S: JournalSink> Session<S> {
    /// Session without a journal (tests, previews).
    pub fn in_memory(project: PatternProject, tol: ToleranceProfile) -> Self {
        Self {
            project,
            engine: Engine::new(tol),
            history: History::new(DEFAULT_HISTORY_LIMIT),
            journal: None,
        }
    }

    /// Session that journals every operation to `sink`, starting from `project`.
    pub fn journaled(
        project: PatternProject,
        tol: ToleranceProfile,
        sink: S,
    ) -> Result<Self, SessionError> {
        let header = JournalHeader::for_base(&project, tol.reference());
        let journal = JournalWriter::create(sink, &header)?;
        Ok(Self {
            project,
            engine: Engine::new(tol),
            history: History::new(DEFAULT_HISTORY_LIMIT),
            journal: Some(journal),
        })
    }

    /// Continue journaling into an already-initialised journal sink whose
    /// header was written for exactly `project` (used by the workspace after
    /// an atomic journal reset). History starts empty.
    pub fn resume_journaled(
        project: PatternProject,
        tol: ToleranceProfile,
        sink: S,
    ) -> Result<Self, SessionError> {
        let header = JournalHeader::for_base(&project, tol.reference());
        Ok(Self {
            project,
            engine: Engine::new(tol),
            history: History::new(DEFAULT_HISTORY_LIMIT),
            journal: Some(JournalWriter::resume(sink, &header)),
        })
    }

    /// Assemble a session from recovered parts (see [`recover`]).
    pub fn from_parts(
        project: PatternProject,
        history: History,
        tol: ToleranceProfile,
        journal: Option<JournalWriter<S>>,
    ) -> Self {
        Self {
            project,
            engine: Engine::new(tol),
            history,
            journal,
        }
    }

    pub fn project(&self) -> &PatternProject {
        &self.project
    }

    pub fn history(&self) -> &History {
        &self.history
    }

    pub fn engine(&self) -> &Engine {
        &self.engine
    }

    /// Detach and return the journal sink (e.g. after a successful save).
    pub fn take_journal(&mut self) -> Option<S> {
        self.journal.take().map(JournalWriter::into_inner)
    }

    fn journal(&mut self, op: JournalOp) -> Result<(), JournalError> {
        let hash = state_hash(&self.project);
        match self.journal.as_mut() {
            Some(j) => j.append(op, hash),
            None => Ok(()),
        }
    }

    /// Apply a command. If journaling fails the in-memory change is rolled back,
    /// so the visible state never runs ahead of durable state.
    pub fn execute(&mut self, cmd: DomainCommand) -> Result<Applied, SessionError> {
        let snapshot = self.project.clone();
        let applied = self.engine.apply(&mut self.project, &cmd)?;
        if let Err(e) = self.journal(JournalOp::Apply {
            command: cmd.clone(),
        }) {
            self.project = snapshot;
            return Err(e.into());
        }
        self.history.record(cmd, applied.delta.clone());
        Ok(applied)
    }

    pub fn undo(&mut self) -> Result<(), SessionError> {
        let snapshot = self.project.clone();
        self.history.undo(&mut self.project)?;
        if let Err(e) = self.journal(JournalOp::Undo) {
            self.history.redo(&mut self.project).ok();
            self.project = snapshot;
            return Err(e.into());
        }
        Ok(())
    }

    pub fn redo(&mut self) -> Result<(), SessionError> {
        let snapshot = self.project.clone();
        self.history.redo(&mut self.project)?;
        if let Err(e) = self.journal(JournalOp::Redo) {
            self.history.undo(&mut self.project).ok();
            self.project = snapshot;
            return Err(e.into());
        }
        Ok(())
    }
}

/// Result of crash recovery.
#[derive(Debug)]
pub struct Recovered {
    pub project: PatternProject,
    pub history: History,
    pub replayed: u64,
    pub truncated_tail: bool,
    /// Verified journal prefix length; truncate the file here before appending.
    pub valid_len: usize,
    pub last_line_sha256: String,
}

/// Rebuild the working state from the last saved base project and its journal.
/// Every replayed step must reproduce the journaled state hash exactly.
pub fn recover(
    base: PatternProject,
    tol: ToleranceProfile,
    journal: &[u8],
) -> Result<Recovered, JournalError> {
    let parsed = parse_journal(journal)?;
    let h = &parsed.header;
    if h.project_id != base.project_id
        || h.base_revision_id != base.revision_id
        || h.base_state_sha256 != state_hash(&base)
        || h.tolerance_profile != tol.reference()
    {
        return Err(JournalError::BaseMismatch);
    }
    let engine = Engine::new(tol);
    let mut project = base;
    let mut history = History::new(DEFAULT_HISTORY_LIMIT);
    for r in &parsed.records {
        let diverged = |reason: String| JournalError::Divergence { seq: r.seq, reason };
        match &r.op {
            JournalOp::Apply { command } => {
                let applied = engine
                    .apply(&mut project, command)
                    .map_err(|e| diverged(e.to_string()))?;
                history.record(command.clone(), applied.delta);
            }
            JournalOp::Undo => {
                history
                    .undo(&mut project)
                    .map_err(|e| diverged(e.to_string()))?;
            }
            JournalOp::Redo => {
                history
                    .redo(&mut project)
                    .map_err(|e| diverged(e.to_string()))?;
            }
        }
        if state_hash(&project) != r.state_sha256 {
            return Err(diverged("state hash mismatch".into()));
        }
    }
    Ok(Recovered {
        project,
        history,
        replayed: parsed.records.len() as u64,
        truncated_tail: parsed.truncated_tail,
        valid_len: parsed.valid_len,
        last_line_sha256: parsed.last_line_sha256,
    })
}
