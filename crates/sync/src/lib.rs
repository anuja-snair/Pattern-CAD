//! # pattern_sync — offline cache and queued sync (P1-053; M4-070, FND-090, INT-007)
//!
//! The desktop works offline. Every saved revision is put in a **content-
//! addressed cache** and a **durable queue**; when a connection exists, the
//! host (the desktop UI) asks for the next push, performs the HTTP request to
//! the sync API (P1-035) and reports the outcome. This crate never talks to
//! the network and **never deletes a local revision** — accepted, conflicting
//! and rejected revisions all stay in the cache.
//!
//! ```text
//! enqueue ─▶ queued ─next_push▶ in_flight ─▶ synced
//!                ▲                  │ transient error (backoff)
//!                └──────────────────┤ no outcome within the lease (crash, lost reply): sent again —
//!                                   │ the server treats a repeated push as a replay
//!                                   ├─▶ conflict  (parent mismatch / revision conflict: user merges)
//!                                   └─▶ rejected  (invalid package, forbidden: kept, shown)
//! ```
//!
//! State is one JSON file written atomically (temp file → fsync → rename).

use pattern_domain::ToleranceRegistry;
use pattern_pattx::{open_bytes, ReadLimits};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};

/// Stable crate role identifier, used by the architecture conformance check.
pub const CRATE_ROLE: &str = "sync";
pub const STATE_SCHEMA: &str = "desktop-sync-state/0.1";
/// Retry backoff: base and ceiling in seconds (transport policy, not tailoring).
pub const BACKOFF_BASE_S: u64 = 5;
pub const BACKOFF_MAX_S: u64 = 900;
/// An in-flight push without an outcome after this many seconds is sent again.
pub const IN_FLIGHT_LEASE_S: u64 = 120;

#[derive(Debug, thiserror::Error)]
pub enum SyncError {
    #[error("I/O: {0}")]
    Io(#[from] std::io::Error),
    #[error("state file is corrupt: {0}")]
    CorruptState(String),
    #[error("package rejected by the kernel reader: {0}")]
    InvalidPackage(String),
    #[error("package belongs to project {found}, this queue is for {expected}")]
    WrongProject { expected: String, found: String },
    #[error("cached object {0} is missing or corrupt")]
    CorruptObject(String),
    #[error("unknown revision {0}")]
    UnknownRevision(String),
    #[error("revision {0} is not in flight")]
    NotInFlight(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum EntryState {
    Queued,
    InFlight {
        attempt: u32,
        since: u64,
    },
    Synced {
        server_status: String,
        branch_point: bool,
    },
    /// Needs a person: merge on the desktop through domain commands.
    Conflict {
        code: String,
    },
    /// Server refused the package; kept locally and shown.
    Rejected {
        code: String,
    },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct QueueEntry {
    pub revision_id: String,
    pub parent_revision_id: Option<String>,
    pub sha256: String,
    #[serde(default)]
    pub resolves: Vec<String>,
    pub state: EntryState,
    pub attempts: u32,
    /// Unix seconds before which the entry is not retried.
    pub not_before: u64,
    pub last_error: Option<String>,
    pub enqueued_at: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RemoteRevision {
    pub revision_id: String,
    pub parent_revision_id: Option<String>,
    pub sha256: String,
    pub status: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SyncStateFile {
    pub schema_version: String,
    pub tenant_id: String,
    pub project_id: String,
    pub queue: Vec<QueueEntry>,
    pub cursor: Option<String>,
    pub heads: Vec<String>,
    pub remote: BTreeMap<String, RemoteRevision>,
}

/// What the host must send (`POST /v1/sync/projects/{project}/push`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PushRequest {
    pub project_id: String,
    pub revision_id: String,
    pub sha256: String,
    /// `X-Expected-Parent` (a revision ID or `none`).
    pub expected_parent: String,
    /// `X-Resolves-Heads` (comma-separated, may be empty).
    pub resolves: String,
    pub attempt: u32,
    pub bytes: Vec<u8>,
}

/// What the host observed.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum PushOutcome {
    /// 200/201: published (or already published — replay).
    Accepted {
        server_status: String,
        branch_point: bool,
        heads: Vec<String>,
    },
    /// 4xx from the server with an error code.
    Refused { http_status: u16, code: String },
    /// Network failure, timeout or 5xx: retry later.
    Transient { detail: String },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SyncStatus {
    pub queued: usize,
    pub in_flight: usize,
    pub synced: usize,
    pub conflicts: Vec<String>,
    pub rejected: Vec<String>,
    pub heads: Vec<String>,
    pub diverged: bool,
    pub missing_remote_objects: Vec<String>,
    /// Earliest retry time among waiting entries.
    pub next_retry_at: Option<u64>,
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}

/// Codes that mean "a person must merge", not "the package is bad".
const CONFLICT_CODES: [&str; 3] = ["parent_mismatch", "revision_conflict", "unknown_parent"];

pub struct SyncStore {
    root: PathBuf,
    state: SyncStateFile,
}

fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), SyncError> {
    let tmp = path.with_extension("tmp");
    {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    fs::rename(&tmp, path)?;
    Ok(())
}

impl SyncStore {
    /// Open (or create) the store for one tenant/project under `root`.
    /// Entries left `in_flight` by a crash are re-sent once their lease expires.
    pub fn open(root: &Path, tenant_id: &str, project_id: &str) -> Result<Self, SyncError> {
        fs::create_dir_all(root.join("objects"))?;
        let path = root.join("sync-state.json");
        let state = if path.exists() {
            let s: SyncStateFile = serde_json::from_slice(&fs::read(&path)?)
                .map_err(|e| SyncError::CorruptState(e.to_string()))?;
            if s.schema_version != STATE_SCHEMA
                || s.tenant_id != tenant_id
                || s.project_id != project_id
            {
                return Err(SyncError::CorruptState(
                    "state belongs to another tenant/project or schema".into(),
                ));
            }
            s
        } else {
            SyncStateFile {
                schema_version: STATE_SCHEMA.into(),
                tenant_id: tenant_id.into(),
                project_id: project_id.into(),
                queue: vec![],
                cursor: None,
                heads: vec![],
                remote: BTreeMap::new(),
            }
        };
        let s = Self {
            root: root.to_path_buf(),
            state,
        };
        s.persist()?;
        Ok(s)
    }

    fn persist(&self) -> Result<(), SyncError> {
        let bytes = serde_json::to_vec_pretty(&self.state).expect("serialisable");
        write_atomic(&self.root.join("sync-state.json"), &bytes)
    }

    fn object_path(&self, sha: &str) -> PathBuf {
        self.root.join("objects").join(format!("{sha}.pattx"))
    }

    /// Store verified bytes in the content-addressed cache; returns the SHA-256.
    fn put_object(&self, bytes: &[u8]) -> Result<String, SyncError> {
        let sha = sha256_hex(bytes);
        let p = self.object_path(&sha);
        if !(p.exists() && fs::read(&p).map(|b| sha256_hex(&b) == sha).unwrap_or(false)) {
            write_atomic(&p, bytes)?;
        }
        Ok(sha)
    }

    /// Read a cached object, verifying its content address.
    pub fn object(&self, sha: &str) -> Result<Vec<u8>, SyncError> {
        let b =
            fs::read(self.object_path(sha)).map_err(|_| SyncError::CorruptObject(sha.into()))?;
        if sha256_hex(&b) != sha {
            return Err(SyncError::CorruptObject(sha.into()));
        }
        Ok(b)
    }

    pub fn state(&self) -> &SyncStateFile {
        &self.state
    }

    /// Queue a locally saved revision (validated with the kernel reader). Idempotent.
    pub fn enqueue(
        &mut self,
        bytes: &[u8],
        resolves: &[String],
        now: u64,
    ) -> Result<QueueEntry, SyncError> {
        let opened = open_bytes(
            bytes,
            &ReadLimits::default(),
            &ToleranceRegistry::with_builtin(),
        )
        .map_err(|e| SyncError::InvalidPackage(e.to_string()))?;
        let m = &opened.manifest;
        if m.project_id.to_string() != self.state.project_id
            || m.tenant_id.to_string() != self.state.tenant_id
        {
            return Err(SyncError::WrongProject {
                expected: self.state.project_id.clone(),
                found: m.project_id.to_string(),
            });
        }
        let sha = self.put_object(bytes)?;
        let rid = m.revision_id.to_string();
        if let Some(e) = self.state.queue.iter().find(|e| e.revision_id == rid) {
            return Ok(e.clone());
        }
        let entry = QueueEntry {
            revision_id: rid,
            parent_revision_id: opened.project.parent_revision_id.map(|p| p.to_string()),
            sha256: sha,
            resolves: resolves.to_vec(),
            state: EntryState::Queued,
            attempts: 0,
            not_before: 0,
            last_error: None,
            enqueued_at: now,
        };
        self.state.queue.push(entry.clone());
        self.persist()?;
        Ok(entry)
    }

    /// Next revision to push, oldest first, respecting backoff. Marks it in flight.
    /// A revision whose parent is still waiting locally is held back (parents first).
    pub fn next_push(&mut self, now: u64) -> Result<Option<PushRequest>, SyncError> {
        let waiting: Vec<String> = self
            .state
            .queue
            .iter()
            .filter(|e| !matches!(e.state, EntryState::Synced { .. }))
            .map(|e| e.revision_id.clone())
            .collect();
        let Some(i) = self.state.queue.iter().position(|e| {
            let ready = match e.state {
                EntryState::Queued => e.not_before <= now,
                EntryState::InFlight { since, .. } => since + IN_FLIGHT_LEASE_S <= now,
                _ => false,
            };
            ready
                && !e
                    .parent_revision_id
                    .as_ref()
                    .is_some_and(|p| waiting.contains(p))
        }) else {
            return Ok(None);
        };
        let bytes = self.object(&self.state.queue[i].sha256)?;
        let e = &mut self.state.queue[i];
        e.attempts += 1;
        e.state = EntryState::InFlight {
            attempt: e.attempts,
            since: now,
        };
        let req = PushRequest {
            project_id: self.state.project_id.clone(),
            revision_id: e.revision_id.clone(),
            sha256: e.sha256.clone(),
            expected_parent: e
                .parent_revision_id
                .clone()
                .unwrap_or_else(|| "none".into()),
            resolves: e.resolves.join(","),
            attempt: e.attempts,
            bytes,
        };
        self.persist()?;
        Ok(Some(req))
    }

    /// Record what happened to an in-flight push.
    pub fn complete(
        &mut self,
        revision_id: &str,
        outcome: PushOutcome,
        now: u64,
    ) -> Result<EntryState, SyncError> {
        let e = self
            .state
            .queue
            .iter_mut()
            .find(|e| e.revision_id == revision_id)
            .ok_or_else(|| SyncError::UnknownRevision(revision_id.into()))?;
        if !matches!(e.state, EntryState::InFlight { .. }) {
            return Err(SyncError::NotInFlight(revision_id.into()));
        }
        match outcome {
            PushOutcome::Accepted {
                server_status,
                branch_point,
                heads,
            } => {
                e.state = EntryState::Synced {
                    server_status,
                    branch_point,
                };
                e.last_error = None;
                self.state.heads = heads;
            }
            PushOutcome::Refused { code, http_status }
                if CONFLICT_CODES.contains(&code.as_str()) =>
            {
                e.state = EntryState::Conflict { code };
                e.last_error = Some(format!("HTTP {http_status}"));
            }
            PushOutcome::Refused { http_status, code }
                if http_status == 429 || http_status == 401 =>
            {
                // Rate limited / token expired: retry after backoff, nothing is wrong with the work.
                e.state = EntryState::Queued;
                e.not_before = now + backoff(e.attempts);
                e.last_error = Some(code);
            }
            PushOutcome::Refused { code, .. } => {
                e.state = EntryState::Rejected { code };
            }
            PushOutcome::Transient { detail } => {
                e.state = EntryState::Queued;
                e.not_before = now + backoff(e.attempts);
                e.last_error = Some(detail.chars().take(200).collect());
            }
        }
        let st = e.state.clone();
        self.persist()?;
        Ok(st)
    }

    /// Re-queue a conflicted/rejected entry after the person acted (e.g. re-parented merge).
    pub fn retry(&mut self, revision_id: &str) -> Result<(), SyncError> {
        let e = self
            .state
            .queue
            .iter_mut()
            .find(|e| e.revision_id == revision_id)
            .ok_or_else(|| SyncError::UnknownRevision(revision_id.into()))?;
        e.state = EntryState::Queued;
        e.not_before = 0;
        self.persist()
    }

    /// Apply a `GET …/state` page (revisions since the cursor, heads).
    pub fn apply_remote(
        &mut self,
        revisions: &[RemoteRevision],
        heads: &[String],
        cursor: Option<String>,
    ) -> Result<(), SyncError> {
        for r in revisions {
            self.state.remote.insert(r.revision_id.clone(), r.clone());
        }
        self.state.heads = heads.to_vec();
        if cursor.is_some() {
            self.state.cursor = cursor;
        }
        self.persist()
    }

    /// Cache a downloaded remote revision (verified against its announced checksum).
    pub fn cache_remote(&mut self, revision_id: &str, bytes: &[u8]) -> Result<(), SyncError> {
        let want = self
            .state
            .remote
            .get(revision_id)
            .map(|r| r.sha256.clone())
            .ok_or_else(|| SyncError::UnknownRevision(revision_id.into()))?;
        if sha256_hex(bytes) != want {
            return Err(SyncError::CorruptObject(want));
        }
        open_bytes(
            bytes,
            &ReadLimits::default(),
            &ToleranceRegistry::with_builtin(),
        )
        .map_err(|e| SyncError::InvalidPackage(e.to_string()))?;
        self.put_object(bytes)?;
        Ok(())
    }

    pub fn status(&self) -> SyncStatus {
        let q = &self.state.queue;
        let missing = self
            .state
            .remote
            .values()
            .filter(|r| r.status != "rejected" && !self.object_path(&r.sha256).exists())
            .map(|r| r.revision_id.clone())
            .collect();
        SyncStatus {
            queued: q.iter().filter(|e| e.state == EntryState::Queued).count(),
            in_flight: q
                .iter()
                .filter(|e| matches!(e.state, EntryState::InFlight { .. }))
                .count(),
            synced: q
                .iter()
                .filter(|e| matches!(e.state, EntryState::Synced { .. }))
                .count(),
            conflicts: q
                .iter()
                .filter(|e| matches!(e.state, EntryState::Conflict { .. }))
                .map(|e| e.revision_id.clone())
                .collect(),
            rejected: q
                .iter()
                .filter(|e| matches!(e.state, EntryState::Rejected { .. }))
                .map(|e| e.revision_id.clone())
                .collect(),
            heads: self.state.heads.clone(),
            diverged: self.state.heads.len() > 1,
            missing_remote_objects: missing,
            next_retry_at: q
                .iter()
                .filter(|e| e.state == EntryState::Queued && e.not_before > 0)
                .map(|e| e.not_before)
                .min(),
        }
    }

    /// Every revision this desktop holds (local or cached remote). Nothing is ever dropped.
    pub fn local_revisions(&self) -> Vec<String> {
        self.state
            .queue
            .iter()
            .map(|e| e.revision_id.clone())
            .collect()
    }
}

/// Exponential backoff in seconds after `attempts` failures.
pub fn backoff(attempts: u32) -> u64 {
    BACKOFF_BASE_S
        .saturating_mul(1u64 << attempts.min(16))
        .min(BACKOFF_MAX_S)
}
