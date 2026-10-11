//! Append-only, hash-chained recovery journal (P1-017; M1-E3 "autosave
//! journal and crash recovery"; FND-050 "commands are serialisable for crash
//! recovery and deterministic replay").
//!
//! JSON Lines. Line 1 is a [`JournalHeader`] binding the journal to an exact
//! base project state. Each following line is a [`JournalRecord`]: a sequence
//! number, the operation (apply / undo / redo), the SHA-256 of the canonical
//! project state *after* the operation, and a hash chain over the previous
//! line. Recovery replays operations through the same engine and verifies
//! every state hash, so nondeterminism or tampering is detected, not hidden.
//!
//! A final line without a terminating newline is a torn write from a crash and
//! is ignored (reported as `truncated_tail`). Any other malformed line fails.

use crate::command::DomainCommand;
use pattern_domain::{PatternProject, ProjectId, RevisionId, ToleranceProfileRef};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::{self, Write};

pub const JOURNAL_FORMAT: &str = "pattern-cad-journal";
pub const JOURNAL_VERSION: &str = "0.1";
/// Hostile-input budget for a single journal line.
pub const MAX_JOURNAL_LINE_BYTES: usize = 1 << 20;

#[derive(Debug, thiserror::Error)]
pub enum JournalError {
    #[error("journal I/O failed: {0}")]
    Io(#[from] io::Error),
    #[error("journal header is missing or invalid")]
    BadHeader,
    #[error("journal belongs to a different base state (project/revision/hash mismatch)")]
    BaseMismatch,
    #[error("journal line {line} is corrupt")]
    Corrupt { line: usize },
    #[error("journal hash chain broken at seq {seq}")]
    ChainBroken { seq: u64 },
    #[error("journal sequence gap at seq {seq}")]
    SequenceGap { seq: u64 },
    #[error("replay diverged at seq {seq}: {reason}")]
    Divergence { seq: u64, reason: String },
}

pub fn hex(bytes: &[u8]) -> String {
    const H: &[u8; 16] = b"0123456789abcdef";
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        s.push(H[(b >> 4) as usize] as char);
        s.push(H[(b & 15) as usize] as char);
    }
    s
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

/// SHA-256 of the canonical JSON serialisation of a project.
pub fn state_hash(project: &PatternProject) -> String {
    sha256_hex(&serde_json::to_vec(project).expect("project serialises"))
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JournalHeader {
    pub format: String,
    pub version: String,
    pub project_id: ProjectId,
    pub base_revision_id: RevisionId,
    pub base_state_sha256: String,
    pub tolerance_profile: ToleranceProfileRef,
    pub engine_version: String,
}

impl JournalHeader {
    pub fn for_base(project: &PatternProject, tol: ToleranceProfileRef) -> Self {
        Self {
            format: JOURNAL_FORMAT.into(),
            version: JOURNAL_VERSION.into(),
            project_id: project.project_id,
            base_revision_id: project.revision_id,
            base_state_sha256: state_hash(project),
            tolerance_profile: tol,
            engine_version: env!("CARGO_PKG_VERSION").into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum JournalOp {
    Apply { command: DomainCommand },
    Undo,
    Redo,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JournalRecord {
    pub seq: u64,
    pub op: JournalOp,
    pub state_sha256: String,
    pub prev_sha256: String,
}

/// A durable byte sink. `sync` must make written bytes durable (fsync).
pub trait JournalSink: Write {
    fn sync(&mut self) -> io::Result<()>;
}

impl JournalSink for std::fs::File {
    fn sync(&mut self) -> io::Result<()> {
        self.sync_data()
    }
}

impl JournalSink for Vec<u8> {
    fn sync(&mut self) -> io::Result<()> {
        Ok(())
    }
}

/// Appends records; every append is flushed and synced before returning.
pub struct JournalWriter<S: JournalSink> {
    sink: S,
    seq: u64,
    prev: String,
}

impl<S: JournalSink> JournalWriter<S> {
    /// Start a new journal with its header.
    pub fn create(mut sink: S, header: &JournalHeader) -> Result<Self, JournalError> {
        let line = serde_json::to_vec(header).expect("header serialises");
        sink.write_all(&line)?;
        sink.write_all(b"\n")?;
        sink.flush()?;
        sink.sync()?;
        Ok(Self {
            sink,
            seq: 0,
            prev: sha256_hex(&line),
        })
    }

    /// Continue a journal whose header (and no records) was already written
    /// to `sink` (e.g. created atomically via a temp file and renamed).
    pub fn resume(sink: S, header: &JournalHeader) -> Self {
        let line = serde_json::to_vec(header).expect("header serialises");
        Self::resume_at(sink, 0, sha256_hex(&line))
    }

    /// Continue appending after a verified journal: `seq` of the last record
    /// and the SHA-256 of the last complete line (see [`ParsedJournal`]).
    pub fn resume_at(sink: S, seq: u64, last_line_sha256: String) -> Self {
        Self {
            sink,
            seq,
            prev: last_line_sha256,
        }
    }

    pub fn append(&mut self, op: JournalOp, state_sha256: String) -> Result<(), JournalError> {
        let record = JournalRecord {
            seq: self.seq + 1,
            op,
            state_sha256,
            prev_sha256: self.prev.clone(),
        };
        let line = serde_json::to_vec(&record).expect("record serialises");
        self.sink.write_all(&line)?;
        self.sink.write_all(b"\n")?;
        self.sink.flush()?;
        self.sink.sync()?;
        self.seq += 1;
        self.prev = sha256_hex(&line);
        Ok(())
    }

    pub fn seq(&self) -> u64 {
        self.seq
    }

    pub fn into_inner(self) -> S {
        self.sink
    }
}

/// Parsed and chain-verified journal (operations are not yet replayed).
#[derive(Debug, Clone, PartialEq)]
pub struct ParsedJournal {
    pub header: JournalHeader,
    pub records: Vec<JournalRecord>,
    pub truncated_tail: bool,
    /// Byte length of the complete, verified prefix (truncate here before appending).
    pub valid_len: usize,
    /// SHA-256 of the last complete line (header if there are no records).
    pub last_line_sha256: String,
}

/// Parse and verify header, sequence and hash chain.
pub fn parse_journal(bytes: &[u8]) -> Result<ParsedJournal, JournalError> {
    let mut lines: Vec<&[u8]> = bytes.split(|b| *b == b'\n').collect();
    // `split` yields a final empty slice when the input ends with '\n'.
    let truncated_tail = match lines.last() {
        Some(&[]) => {
            lines.pop();
            false
        }
        Some(_) => {
            lines.pop(); // torn final write: ignored
            true
        }
        None => false,
    };
    let (first, rest) = lines.split_first().ok_or(JournalError::BadHeader)?;
    if first.len() > MAX_JOURNAL_LINE_BYTES {
        return Err(JournalError::BadHeader);
    }
    let header: JournalHeader =
        serde_json::from_slice(first).map_err(|_| JournalError::BadHeader)?;
    if header.format != JOURNAL_FORMAT || header.version != JOURNAL_VERSION {
        return Err(JournalError::BadHeader);
    }
    let mut prev = sha256_hex(first);
    let mut valid_len = first.len() + 1;
    let mut records = Vec::with_capacity(rest.len());
    for (i, line) in rest.iter().enumerate() {
        if line.len() > MAX_JOURNAL_LINE_BYTES {
            return Err(JournalError::Corrupt { line: i + 2 });
        }
        let r: JournalRecord =
            serde_json::from_slice(line).map_err(|_| JournalError::Corrupt { line: i + 2 })?;
        let expected_seq = i as u64 + 1;
        if r.seq != expected_seq {
            return Err(JournalError::SequenceGap { seq: expected_seq });
        }
        if r.prev_sha256 != prev {
            return Err(JournalError::ChainBroken { seq: r.seq });
        }
        prev = sha256_hex(line);
        valid_len += line.len() + 1;
        records.push(r);
    }
    Ok(ParsedJournal {
        header,
        records,
        truncated_tail,
        valid_len,
        last_line_sha256: prev,
    })
}
