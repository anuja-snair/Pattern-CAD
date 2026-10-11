//! Secure `.pattx` reader and migration dispatch (P1-019).
//!
//! The package is hostile input. Before any JSON is parsed the reader
//! enforces size/entry budgets and rejects absolute or traversing paths,
//! backslashes, case-insensitive duplicates, symlinks, encrypted entries,
//! unsupported compression and excessive compression ratios. Entry bytes are
//! read with hard limits (declared sizes are not trusted) and must match the
//! manifest's size and SHA-256 exactly. Every entry must be listed in the
//! manifest and every listed entry must exist.
//!
//! After parsing, the project is reassembled, cross-checked against the
//! manifest (IDs, schema, restrictions, tolerance profile) and validated; a
//! package that is not `saveable` is rejected with typed diagnostics.

use crate::manifest::*;
use crate::writer::PackageExtras;
use pattern_domain::{
    GarmentModel, LifecycleStatus, MaterialDefinition, PatternPiece, PatternProject, ProjectId,
    Provenance, RevisionId, TenantId, ToleranceRegistry, CGDM_SCHEMA_VERSION,
};
use pattern_validation::{validate_project, ValidationLevel, ValidationReport};
use serde::Deserialize;
use std::collections::{BTreeMap, BTreeSet};
use std::io::{Cursor, Read};
use std::path::Path;
use zip::CompressionMethod;

/// Resource budgets for untrusted packages.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadLimits {
    pub max_package_bytes: u64,
    pub max_entries: usize,
    pub max_entry_bytes: u64,
    pub max_total_bytes: u64,
    /// Maximum uncompressed/compressed ratio for compressed entries.
    pub max_compression_ratio: u64,
    pub max_path_len: usize,
}

impl Default for ReadLimits {
    fn default() -> Self {
        Self {
            max_package_bytes: 256 << 20,
            max_entries: 4_096,
            max_entry_bytes: 64 << 20,
            max_total_bytes: 256 << 20,
            max_compression_ratio: 100,
            max_path_len: 255,
        }
    }
}

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum ReadError {
    #[error("package exceeds the size budget")]
    PackageTooLarge,
    #[error("not a readable ZIP container: {0}")]
    NotZip(String),
    #[error("package has too many entries")]
    TooManyEntries,
    #[error("unsafe entry path '{0}'")]
    UnsafePath(String),
    #[error("duplicate entry path '{0}' (case-insensitive)")]
    DuplicatePath(String),
    #[error("entry '{0}' is a symbolic link")]
    Symlink(String),
    #[error("entry '{0}' is encrypted")]
    Encrypted(String),
    #[error("entry '{0}' uses an unsupported compression method")]
    UnsupportedCompression(String),
    #[error("entry '{0}' exceeds the size budget")]
    EntryTooLarge(String),
    #[error("entry '{0}' exceeds the compression-ratio budget")]
    CompressionRatio(String),
    #[error("package exceeds the total uncompressed size budget")]
    TotalTooLarge,
    #[error("manifest.json is missing")]
    MissingManifest,
    #[error("manifest is invalid: {0}")]
    ManifestInvalid(String),
    #[error("not a .pattx package (format '{0}')")]
    UnknownFormat(String),
    #[error("unsupported .pattx format_version '{0}'")]
    UnsupportedVersion(String),
    #[error("entry '{0}' is not listed in the manifest")]
    UnlistedEntry(String),
    #[error("manifest entry '{0}' is missing from the package")]
    MissingEntry(String),
    #[error("required entry '{0}' is missing")]
    MissingRequired(String),
    #[error("entry '{0}' size does not match the manifest")]
    SizeMismatch(String),
    #[error("entry '{0}' checksum does not match the manifest")]
    ChecksumMismatch(String),
    #[error("entry '{path}' is invalid: {detail}")]
    InvalidEntry { path: String, detail: String },
    #[error("manifest and model disagree: {0}")]
    Inconsistent(String),
    #[error("unknown tolerance profile {0}")]
    UnknownTolerance(String),
    #[error("package is not saveable: {0}")]
    NotSaveable(String),
}

/// A successfully opened and validated package.
#[derive(Debug, Clone)]
pub struct OpenedPackage {
    pub manifest: Manifest,
    pub project: PatternProject,
    pub extras: PackageExtras,
    pub report: ValidationReport,
}

/// Validate an entry path. Returns the case-folded key used for duplicate checks.
pub fn check_path(path: &str, limits: &ReadLimits) -> Result<String, ReadError> {
    let bad = || ReadError::UnsafePath(path.chars().take(80).collect());
    if path.is_empty()
        || path.len() > limits.max_path_len
        || path.starts_with('/')
        || path.contains('\\')
        || path.contains(':')
        || path.contains("//")
    {
        return Err(bad());
    }
    if !path
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-' | b'/'))
    {
        return Err(bad());
    }
    let trimmed = path.strip_suffix('/').unwrap_or(path);
    if trimmed
        .split('/')
        .any(|seg| seg.is_empty() || seg == "." || seg == "..")
    {
        return Err(bad());
    }
    Ok(path.to_ascii_lowercase())
}

fn allowed_location(path: &str) -> bool {
    matches!(
        path,
        MANIFEST
            | MODEL
            | BLOCKS
            | GRADES
            | GEN_PLAN
            | GEN_REPORT
            | MATERIALS
            | PROVENANCE
            | APPROVAL
    ) || (path.starts_with(PIECES_DIR)
        && path.ends_with(".json")
        && path[PIECES_DIR.len()..].find('/').is_none())
        || (path.starts_with(RESOURCES_DIR) && path[RESOURCES_DIR.len()..].find('/').is_none())
        || (path.starts_with(PREVIEWS_DIR) && path[PREVIEWS_DIR.len()..].find('/').is_none())
}

/// Read every entry under the budgets; returns `path -> bytes`.
fn read_entries(bytes: &[u8], limits: &ReadLimits) -> Result<BTreeMap<String, Vec<u8>>, ReadError> {
    if bytes.len() as u64 > limits.max_package_bytes {
        return Err(ReadError::PackageTooLarge);
    }
    let mut zip =
        zip::ZipArchive::new(Cursor::new(bytes)).map_err(|e| ReadError::NotZip(e.to_string()))?;
    if zip.len() > limits.max_entries {
        return Err(ReadError::TooManyEntries);
    }
    let mut seen = BTreeSet::new();
    let mut out = BTreeMap::new();
    let mut total: u64 = 0;
    for i in 0..zip.len() {
        let f = zip
            .by_index_raw(i)
            .map_err(|e| ReadError::NotZip(e.to_string()))?;
        let name = f
            .name()
            .map_err(|_| ReadError::UnsafePath("<non-utf8>".into()))?
            .into_owned();
        let key = check_path(&name, limits)?;
        if !seen.insert(key) {
            return Err(ReadError::DuplicatePath(name));
        }
        if f.is_symlink() {
            return Err(ReadError::Symlink(name));
        }
        if f.encrypted() {
            return Err(ReadError::Encrypted(name));
        }
        if f.is_dir() {
            continue; // directory markers carry no data
        }
        if !allowed_location(&name) {
            return Err(ReadError::UnlistedEntry(name));
        }
        let method = f.compression();
        if !matches!(
            method,
            CompressionMethod::Stored | CompressionMethod::Deflated
        ) {
            return Err(ReadError::UnsupportedCompression(name));
        }
        let declared = f.size();
        if declared > limits.max_entry_bytes {
            return Err(ReadError::EntryTooLarge(name));
        }
        if method != CompressionMethod::Stored {
            let compressed = f.compressed_size().max(1);
            if declared / compressed > limits.max_compression_ratio {
                return Err(ReadError::CompressionRatio(name));
            }
        }
        total = total.saturating_add(declared);
        if total > limits.max_total_bytes {
            return Err(ReadError::TotalTooLarge);
        }
        out.insert(name, Vec::new());
        drop(f);
    }
    // Second pass: decompress with hard limits (declared sizes are untrusted).
    for i in 0..zip.len() {
        let mut f = zip
            .by_index(i)
            .map_err(|e| ReadError::NotZip(e.to_string()))?;
        if f.is_dir() {
            continue;
        }
        let name = f
            .name()
            .map_err(|_| ReadError::UnsafePath("<non-utf8>".into()))?
            .into_owned();
        let compressed = f.compressed_size().max(1);
        let is_stored = f.compression() == CompressionMethod::Stored;
        let mut data = Vec::new();
        (&mut f)
            .take(limits.max_entry_bytes + 1)
            .read_to_end(&mut data)
            .map_err(|e| ReadError::InvalidEntry {
                path: name.clone(),
                detail: e.to_string(),
            })?;
        if data.len() as u64 > limits.max_entry_bytes {
            return Err(ReadError::EntryTooLarge(name));
        }
        if !is_stored && data.len() as u64 / compressed > limits.max_compression_ratio {
            return Err(ReadError::CompressionRatio(name));
        }
        out.insert(name, data);
    }
    let real_total: u64 = out.values().map(|v| v.len() as u64).sum();
    if real_total > limits.max_total_bytes {
        return Err(ReadError::TotalTooLarge);
    }
    Ok(out)
}

fn json<T: for<'de> Deserialize<'de>>(
    entries: &BTreeMap<String, Vec<u8>>,
    path: &str,
) -> Result<T, ReadError> {
    let bytes = entries
        .get(path)
        .ok_or_else(|| ReadError::MissingRequired(path.into()))?;
    serde_json::from_slice(bytes).map_err(|e| ReadError::InvalidEntry {
        path: path.into(),
        detail: e.to_string(),
    })
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ModelEntry {
    project_id: ProjectId,
    schema_version: String,
    tenant_id: TenantId,
    revision_id: RevisionId,
    #[serde(default)]
    parent_revision_id: Option<RevisionId>,
    status: LifecycleStatus,
    name: String,
    garment_models: Vec<GarmentModel>,
    #[serde(default)]
    extensions: pattern_domain::ExtensionMap,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct MaterialsEntry {
    schema_version: String,
    materials: Vec<MaterialDefinition>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ProvenanceEntry {
    schema_version: String,
    project: Provenance,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ListEntry {
    schema_version: String,
    items: Vec<serde_json::Value>,
}

fn expect_schema(path: &str, found: &str, want: &str) -> Result<(), ReadError> {
    if found == want {
        Ok(())
    } else {
        Err(ReadError::InvalidEntry {
            path: path.into(),
            detail: format!("schema_version '{found}', expected '{want}'"),
        })
    }
}

/// Migration dispatch by `(format, format_version)`. Only v0.1 exists; a future
/// migration produces a *new* revision and never rewrites the source file.
fn dispatch(format: &str, version: &str) -> Result<(), ReadError> {
    if format != PATTX_FORMAT {
        return Err(ReadError::UnknownFormat(format.chars().take(32).collect()));
    }
    match version {
        PATTX_FORMAT_VERSION => Ok(()),
        other => Err(ReadError::UnsupportedVersion(
            other.chars().take(16).collect(),
        )),
    }
}

fn read_v0_1(
    manifest: Manifest,
    entries: BTreeMap<String, Vec<u8>>,
    registry: &ToleranceRegistry,
) -> Result<OpenedPackage, ReadError> {
    // Manifest ⇄ entries: exact set equality, sizes and checksums.
    let listed: BTreeSet<&str> = manifest.entries.iter().map(|e| e.path.as_str()).collect();
    if listed.len() != manifest.entries.len() {
        return Err(ReadError::ManifestInvalid(
            "duplicate entry in manifest".into(),
        ));
    }
    for path in entries.keys() {
        if path != MANIFEST && !listed.contains(path.as_str()) {
            return Err(ReadError::UnlistedEntry(path.clone()));
        }
    }
    for e in &manifest.entries {
        let data = entries
            .get(&e.path)
            .ok_or_else(|| ReadError::MissingEntry(e.path.clone()))?;
        if data.len() as u64 != e.size_bytes {
            return Err(ReadError::SizeMismatch(e.path.clone()));
        }
        if sha256_hex(data) != e.sha256 {
            return Err(ReadError::ChecksumMismatch(e.path.clone()));
        }
    }

    let model: ModelEntry = json(&entries, MODEL)?;
    let materials: MaterialsEntry = json(&entries, MATERIALS)?;
    expect_schema(MATERIALS, &materials.schema_version, "pattx-materials/0.1")?;
    let provenance: ProvenanceEntry = json(&entries, PROVENANCE)?;
    expect_schema(
        PROVENANCE,
        &provenance.schema_version,
        "pattx-provenance/0.1",
    )?;
    let blocks: ListEntry = json(&entries, BLOCKS)?;
    expect_schema(BLOCKS, &blocks.schema_version, "pattx-block-references/0.1")?;
    let grades: ListEntry = json(&entries, GRADES)?;
    expect_schema(GRADES, &grades.schema_version, "pattx-grade-rules/0.1")?;

    let mut pieces = Vec::new();
    for (path, _) in entries.iter().filter(|(p, _)| p.starts_with(PIECES_DIR)) {
        let piece: PatternPiece = json(&entries, path)?;
        if path != &format!("{PIECES_DIR}{}.json", piece.piece_id) {
            return Err(ReadError::InvalidEntry {
                path: path.clone(),
                detail: "file name does not match piece_id".into(),
            });
        }
        pieces.push(piece);
    }

    let mut project = PatternProject {
        project_id: model.project_id,
        schema_version: model.schema_version,
        tenant_id: model.tenant_id,
        revision_id: model.revision_id,
        parent_revision_id: model.parent_revision_id,
        status: model.status,
        name: model.name,
        garment_models: model.garment_models,
        materials: materials.materials,
        pieces,
        provenance: provenance.project,
        extensions: model.extensions,
    };
    project.normalise();

    if manifest.schema_version != project.schema_version
        || project.schema_version != CGDM_SCHEMA_VERSION
    {
        return Err(ReadError::Inconsistent("schema_version".into()));
    }
    if (
        manifest.project_id,
        manifest.revision_id,
        manifest.tenant_id,
    ) != (project.project_id, project.revision_id, project.tenant_id)
    {
        return Err(ReadError::Inconsistent(
            "project/revision/tenant identifiers".into(),
        ));
    }
    if manifest.restriction_labels != project.provenance.restriction_labels {
        return Err(ReadError::Inconsistent("restriction labels".into()));
    }
    let tol = registry.resolve(&manifest.tolerance_profile).map_err(|_| {
        ReadError::UnknownTolerance(format!(
            "{}@{}",
            manifest.tolerance_profile.profile_id, manifest.tolerance_profile.version
        ))
    })?;
    let report = validate_project(&project, tol);
    if let Some(f) = report.blocking(ValidationLevel::Saveable).next() {
        return Err(ReadError::NotSaveable(format!(
            "{}: {}",
            f.rule_id, f.message
        )));
    }

    let opt = |p: &str| -> Result<Option<serde_json::Value>, ReadError> {
        if entries.contains_key(p) {
            json(&entries, p).map(Some)
        } else {
            Ok(None)
        }
    };
    let extras = PackageExtras {
        block_references: blocks.items,
        grade_rules: grades.items,
        generation_plan: opt(GEN_PLAN)?,
        generation_report: opt(GEN_REPORT)?,
        approval_signature: opt(APPROVAL)?,
        previews: entries
            .iter()
            .filter(|(p, _)| p.starts_with(PREVIEWS_DIR))
            .map(|(p, b)| (p[PREVIEWS_DIR.len()..].to_owned(), b.clone()))
            .collect(),
    };
    Ok(OpenedPackage {
        manifest,
        project,
        extras,
        report,
    })
}

/// Open untrusted `.pattx` bytes.
pub fn open_bytes(
    bytes: &[u8],
    limits: &ReadLimits,
    registry: &ToleranceRegistry,
) -> Result<OpenedPackage, ReadError> {
    let entries = read_entries(bytes, limits)?;
    let raw = entries.get(MANIFEST).ok_or(ReadError::MissingManifest)?;
    // Peek at format/version before strict parsing so newer versions get a
    // precise "unsupported version" error instead of a field error.
    #[derive(Deserialize)]
    struct Head {
        format: String,
        format_version: String,
    }
    let head: Head =
        serde_json::from_slice(raw).map_err(|e| ReadError::ManifestInvalid(e.to_string()))?;
    dispatch(&head.format, &head.format_version)?;
    let manifest: Manifest =
        serde_json::from_slice(raw).map_err(|e| ReadError::ManifestInvalid(e.to_string()))?;
    if !is_rfc3339_utc(&manifest.created_at) {
        return Err(ReadError::ManifestInvalid("created_at".into()));
    }
    read_v0_1(manifest, entries, registry)
}

/// Open a `.pattx` file. The file size is checked before it is read.
pub fn open_path(
    path: &Path,
    limits: &ReadLimits,
    registry: &ToleranceRegistry,
) -> Result<OpenedPackage, ReadError> {
    let meta = std::fs::metadata(path).map_err(|e| ReadError::NotZip(e.to_string()))?;
    if meta.len() > limits.max_package_bytes {
        return Err(ReadError::PackageTooLarge);
    }
    let bytes = std::fs::read(path).map_err(|e| ReadError::NotZip(e.to_string()))?;
    open_bytes(&bytes, limits, registry)
}
