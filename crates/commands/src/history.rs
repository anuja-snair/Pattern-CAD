//! Undo/redo over committed transactions (P1-017).
//!
//! Undo restores the exact pre-transaction pieces; redo restores the exact
//! post-transaction pieces. Both first verify that the affected pieces are in
//! the state the history expects, so history can never be applied to a
//! diverged project. Geometry and semantic metadata are covered alike.

use crate::command::DomainCommand;
use crate::engine::PieceDelta;
use pattern_domain::{PatternPiece, PatternProject};

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum HistoryError {
    #[error("nothing to undo")]
    NothingToUndo,
    #[error("nothing to redo")]
    NothingToRedo,
    #[error("project diverged from history; refusing to {0}")]
    Diverged(&'static str),
}

#[derive(Debug, Clone, PartialEq)]
pub struct HistoryEntry {
    pub command: DomainCommand,
    pub delta: PieceDelta,
}

#[derive(Debug, Clone)]
pub struct History {
    undo: Vec<HistoryEntry>,
    redo: Vec<HistoryEntry>,
    limit: usize,
}

fn matches(project: &PatternProject, pieces: &[PatternPiece]) -> bool {
    pieces.iter().all(|p| project.piece(p.piece_id) == Some(p))
}

fn restore(project: &mut PatternProject, pieces: &[PatternPiece]) {
    for p in pieces {
        if let Some(slot) = project.piece_mut(p.piece_id) {
            *slot = p.clone();
        }
    }
}

impl History {
    /// `limit` bounds memory; the oldest entries are dropped first.
    pub fn new(limit: usize) -> Self {
        Self {
            undo: Vec::new(),
            redo: Vec::new(),
            limit: limit.max(1),
        }
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn undo_depth(&self) -> usize {
        self.undo.len()
    }

    /// Record a committed transaction; clears the redo stack.
    pub fn record(&mut self, command: DomainCommand, delta: PieceDelta) {
        self.redo.clear();
        self.undo.push(HistoryEntry { command, delta });
        if self.undo.len() > self.limit {
            self.undo.remove(0);
        }
    }

    pub fn undo(&mut self, project: &mut PatternProject) -> Result<&HistoryEntry, HistoryError> {
        let entry = self.undo.last().ok_or(HistoryError::NothingToUndo)?;
        if !matches(project, &entry.delta.after) {
            return Err(HistoryError::Diverged("undo"));
        }
        restore(project, &entry.delta.before);
        let entry = self.undo.pop().expect("checked");
        self.redo.push(entry);
        Ok(self.redo.last().expect("pushed"))
    }

    pub fn redo(&mut self, project: &mut PatternProject) -> Result<&HistoryEntry, HistoryError> {
        let entry = self.redo.last().ok_or(HistoryError::NothingToRedo)?;
        if !matches(project, &entry.delta.before) {
            return Err(HistoryError::Diverged("redo"));
        }
        restore(project, &entry.delta.after);
        let entry = self.redo.pop().expect("checked");
        self.undo.push(entry);
        Ok(self.undo.last().expect("pushed"))
    }
}
