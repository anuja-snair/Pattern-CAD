//! # pattern_workspace — local project lifecycle (P1-020)
//!
//! On disk a project is two files side by side:
//!
//! ```text
//! <name>.pattx           last saved, validated, immutable revision
//! <name>.pattx.journal   every command since that save (hash-chained, fsynced)
//! ```
//!
//! * **Edit:** commands go through a journaled `Session`; each is durable
//!   before it is visible.
//! * **Save:** the working state is written as a *new* revision (caller supplies
//!   the revision ID; parent = previous revision) via atomic replace; then the
//!   journal is atomically reset to the new base.
//! * **Open / recover:** if a journal exists and its base is the saved
//!   revision, it is replayed and every state hash verified. If its base is the
//!   saved revision's *parent*, the process crashed between the two save steps:
//!   the journal is already incorporated and is archived (never deleted). Any
//!   other journal is a conflict and is left untouched for the operator.
//!
//! The workspace never deletes user work.

use pattern_commands::{
    parse_journal, recover, Applied, DomainCommand, JournalError, JournalHeader, JournalSink,
    JournalWriter, Session, SessionError,
};
use pattern_domain::{PatternProject, RevisionId, ToleranceProfile, ToleranceRegistry};
use pattern_pattx::{
    open_path, save as save_pattx, PackageExtras, PattxError, ReadError, ReadLimits, WriteOptions,
};
use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};

/// Stable crate role identifier, used by the architecture conformance check.
pub const CRATE_ROLE: &str = "workspace";

#[derive(Debug, thiserror::Error)]
pub enum WorkspaceError {
    #[error(transparent)]
    Read(#[from] ReadError),
    #[error(transparent)]
    Write(#[from] PattxError),
    #[error(transparent)]
    Session(#[from] SessionError),
    #[error(transparent)]
    Journal(#[from] JournalError),
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("a project already exists at {0}")]
    AlreadyExists(PathBuf),
    #[error("journal {0} does not belong to this project revision; left untouched for review")]
    JournalConflict(PathBuf),
    #[error("new revision id must differ from the current revision")]
    RevisionReused,
}

/// What `open` found and did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RecoveryOutcome {
    /// No unsaved work (no journal, or a journal with no operations).
    Clean,
    /// Journal replayed onto the saved revision.
    Replayed {
        operations: u64,
        truncated_tail: bool,
    },
    /// Journal belonged to the previous revision (crash mid-save) and was archived.
    ArchivedStaleJournal { archived_to: PathBuf },
}

pub fn journal_path(package: &Path) -> PathBuf {
    let mut p = package.as_os_str().to_owned();
    p.push(".journal");
    PathBuf::from(p)
}

/// Atomically create a fresh journal for `base` (temp file → fsync → rename).
fn reset_journal(
    package: &Path,
    base: &PatternProject,
    tol: &ToleranceProfile,
) -> Result<File, WorkspaceError> {
    let final_path = journal_path(package);
    let tmp = {
        let mut p = final_path.as_os_str().to_owned();
        p.push(format!(".{}.tmp", std::process::id()));
        PathBuf::from(p)
    };
    {
        let f = OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(true)
            .open(&tmp)?;
        let w = JournalWriter::create(f, &JournalHeader::for_base(base, tol.reference()))?;
        let mut f = w.into_inner();
        f.sync()?;
    }
    std::fs::rename(&tmp, &final_path)?;
    Ok(OpenOptions::new().append(true).open(&final_path)?)
}

pub struct Workspace {
    path: PathBuf,
    tol: ToleranceProfile,
    extras: PackageExtras,
    session: Session<File>,
}

impl Workspace {
    /// Create a new project file (fails if one exists) and start its journal.
    pub fn create(
        path: &Path,
        project: PatternProject,
        tol: ToleranceProfile,
        created_at: &str,
    ) -> Result<Self, WorkspaceError> {
        if path.exists() {
            return Err(WorkspaceError::AlreadyExists(path.to_owned()));
        }
        let extras = PackageExtras::default();
        save_pattx(
            path,
            &project,
            &extras,
            &tol,
            &WriteOptions {
                created_at: created_at.into(),
            },
        )?;
        let journal = reset_journal(path, &project, &tol)?;
        let session = Session::resume_journaled(project, tol.clone(), journal)?;
        Ok(Self {
            path: path.to_owned(),
            tol,
            extras,
            session,
        })
    }

    /// Open a project, recovering un-saved work from its journal if present.
    pub fn open(
        path: &Path,
        registry: &ToleranceRegistry,
    ) -> Result<(Self, RecoveryOutcome), WorkspaceError> {
        let opened = open_path(path, &ReadLimits::default(), registry)?;
        let tol = registry
            .resolve(&opened.manifest.tolerance_profile)
            .map_err(|_| {
                ReadError::UnknownTolerance(
                    opened.manifest.tolerance_profile.profile_id.to_string(),
                )
            })?
            .clone();
        let saved = opened.project;
        let jpath = journal_path(path);
        let (session, outcome) = if jpath.exists() {
            let bytes = std::fs::read(&jpath)?;
            match recover(saved.clone(), tol.clone(), &bytes) {
                Ok(r) => {
                    // Keep the existing journal (never rewrite recovered work):
                    // drop only a torn tail, then continue the hash chain.
                    if r.truncated_tail {
                        // Separate write handle: Windows refuses set_len on an
                        // append-only handle.
                        let f = OpenOptions::new().write(true).open(&jpath)?;
                        f.set_len(r.valid_len as u64)?;
                        f.sync_all()?;
                    }
                    let file = OpenOptions::new().append(true).open(&jpath)?;
                    let writer = JournalWriter::resume_at(file, r.replayed, r.last_line_sha256);
                    let outcome = if r.replayed == 0 && !r.truncated_tail {
                        RecoveryOutcome::Clean
                    } else {
                        RecoveryOutcome::Replayed {
                            operations: r.replayed,
                            truncated_tail: r.truncated_tail,
                        }
                    };
                    (
                        Session::from_parts(r.project, r.history, tol.clone(), Some(writer)),
                        outcome,
                    )
                }
                Err(JournalError::BaseMismatch) => {
                    let header = parse_journal(&bytes)
                        .map(|p| p.header)
                        .map_err(|_| WorkspaceError::JournalConflict(jpath.clone()))?;
                    let stale = header.project_id == saved.project_id
                        && Some(header.base_revision_id) == saved.parent_revision_id;
                    if !stale {
                        return Err(WorkspaceError::JournalConflict(jpath));
                    }
                    let archived = {
                        let mut p = jpath.as_os_str().to_owned();
                        p.push(format!(".{}.stale", header.base_revision_id));
                        PathBuf::from(p)
                    };
                    std::fs::rename(&jpath, &archived)?;
                    let journal = reset_journal(path, &saved, &tol)?;
                    (
                        Session::resume_journaled(saved, tol.clone(), journal)?,
                        RecoveryOutcome::ArchivedStaleJournal {
                            archived_to: archived,
                        },
                    )
                }
                Err(e) => return Err(e.into()),
            }
        } else {
            let journal = reset_journal(path, &saved, &tol)?;
            (
                Session::resume_journaled(saved, tol.clone(), journal)?,
                RecoveryOutcome::Clean,
            )
        };
        Ok((
            Self {
                path: path.to_owned(),
                tol,
                extras: opened.extras,
                session,
            },
            outcome,
        ))
    }

    pub fn project(&self) -> &PatternProject {
        self.session.project()
    }

    pub fn session(&self) -> &Session<File> {
        &self.session
    }

    pub fn execute(&mut self, cmd: DomainCommand) -> Result<Applied, WorkspaceError> {
        Ok(self.session.execute(cmd)?)
    }

    pub fn undo(&mut self) -> Result<(), WorkspaceError> {
        Ok(self.session.undo()?)
    }

    pub fn redo(&mut self) -> Result<(), WorkspaceError> {
        Ok(self.session.redo()?)
    }

    /// Save the working state as a new immutable revision and reset the journal.
    /// Returns the SHA-256 of the written package.
    pub fn save(
        &mut self,
        new_revision: RevisionId,
        created_at: &str,
    ) -> Result<String, WorkspaceError> {
        let current = self.session.project();
        if new_revision == current.revision_id {
            return Err(WorkspaceError::RevisionReused);
        }
        let mut next = current.clone();
        next.parent_revision_id = Some(current.revision_id);
        next.revision_id = new_revision;
        // Step 1: atomic package replace (validated before rename).
        let digest = save_pattx(
            &self.path,
            &next,
            &self.extras,
            &self.tol,
            &WriteOptions {
                created_at: created_at.into(),
            },
        )?;
        // Release our handle on the old journal first: Windows cannot rename
        // over a file that is still open.
        drop(self.session.take_journal());
        // Step 2: atomic journal reset to the new base. A crash between the
        // steps leaves a journal whose base is `next.parent_revision_id`,
        // which `open` recognises as already incorporated.
        let journal = reset_journal(&self.path, &next, &self.tol)?;
        self.session = Session::resume_journaled(next, self.tol.clone(), journal)?;
        Ok(digest)
    }
}
