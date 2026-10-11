//! Manifest and fixed entry names.

use pattern_domain::{ProjectId, RestrictionLabel, RevisionId, TenantId, ToleranceProfileRef};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

pub const PATTX_FORMAT: &str = "pattx";
pub const PATTX_FORMAT_VERSION: &str = "0.1";
pub const MEDIA_JSON: &str = "application/json";

pub const MANIFEST: &str = "manifest.json";
pub const MODEL: &str = "model.json";
pub const BLOCKS: &str = "blocks/block-references.json";
pub const GRADES: &str = "grades/grade-rules.json";
pub const GEN_PLAN: &str = "mtm/generation-plan.json";
pub const GEN_REPORT: &str = "mtm/generation-report.json";
pub const MATERIALS: &str = "materials/materials.json";
pub const PROVENANCE: &str = "audit/provenance.json";
pub const APPROVAL: &str = "signatures/approval.json";
pub const PIECES_DIR: &str = "pieces/";
pub const RESOURCES_DIR: &str = "resources/";
pub const PREVIEWS_DIR: &str = "previews/";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Generator {
    pub name: String,
    pub version: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ManifestEntry {
    pub path: String,
    pub sha256: String,
    pub media_type: String,
    pub size_bytes: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub format: String,
    pub format_version: String,
    pub schema_version: String,
    pub project_id: ProjectId,
    pub revision_id: RevisionId,
    pub tenant_id: TenantId,
    /// RFC 3339 UTC timestamp supplied by the caller (the writer never reads a clock).
    pub created_at: String,
    pub generator: Generator,
    pub restriction_labels: Vec<RestrictionLabel>,
    pub tolerance_profile: ToleranceProfileRef,
    /// Sorted by path; excludes `manifest.json` itself.
    pub entries: Vec<ManifestEntry>,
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

/// `YYYY-MM-DDTHH:MM:SSZ` (second precision, UTC) — the only accepted form.
pub fn is_rfc3339_utc(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 20
        && b.iter().enumerate().all(|(i, c)| match i {
            4 | 7 => *c == b'-',
            10 => *c == b'T',
            13 | 16 => *c == b':',
            19 => *c == b'Z',
            _ => c.is_ascii_digit(),
        })
}

/// Canonical JSON bytes (see crate docs).
pub fn canonical_json<T: Serialize>(value: &T) -> Vec<u8> {
    let mut v = serde_json::to_vec(value).expect("domain types serialise");
    v.push(b'\n');
    v
}
