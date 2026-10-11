//! Deterministic package writer and atomic save (P1-018).

use crate::manifest::*;
use crate::PattxError;
use pattern_domain::{MaterialDefinition, PatternProject, Provenance, ToleranceProfile};
use pattern_validation::{validate_project, ValidationLevel};
use serde::Serialize;
use std::io::{Cursor, Write};
use std::path::Path;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, DateTime, ZipWriter};

/// Optional/opaque package members. Phase 1 keeps these as validated JSON
/// values; their typed contracts arrive with their owning issues.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PackageExtras {
    pub block_references: Vec<serde_json::Value>,
    pub grade_rules: Vec<serde_json::Value>,
    pub generation_plan: Option<serde_json::Value>,
    pub generation_report: Option<serde_json::Value>,
    pub approval_signature: Option<serde_json::Value>,
    /// Disposable previews: `(file name, bytes)`, stored under `previews/`.
    pub previews: Vec<(String, Vec<u8>)>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WriteOptions {
    /// RFC 3339 UTC, e.g. `2026-10-11T10:00:00Z`.
    pub created_at: String,
}

/// `model.json`: the project minus members stored in their own entries.
#[derive(Serialize)]
struct ModelEntry<'a> {
    project_id: &'a pattern_domain::ProjectId,
    schema_version: &'a str,
    tenant_id: &'a pattern_domain::TenantId,
    revision_id: &'a pattern_domain::RevisionId,
    #[serde(skip_serializing_if = "Option::is_none")]
    parent_revision_id: &'a Option<pattern_domain::RevisionId>,
    status: &'a pattern_domain::LifecycleStatus,
    name: &'a str,
    garment_models: &'a [pattern_domain::GarmentModel],
    #[serde(skip_serializing_if = "pattern_domain::ExtensionMap::is_empty")]
    extensions: &'a pattern_domain::ExtensionMap,
}

#[derive(Serialize)]
struct ListEntry<'a, T> {
    schema_version: &'static str,
    items: &'a [T],
}

#[derive(Serialize)]
struct MaterialsEntry<'a> {
    schema_version: &'static str,
    materials: &'a [MaterialDefinition],
}

#[derive(Serialize)]
struct ProvenanceEntry<'a> {
    schema_version: &'static str,
    project: &'a Provenance,
}

fn safe_preview_name(name: &str) -> bool {
    !name.is_empty()
        && name.len() <= 64
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.')
        && !name.starts_with('.')
}

/// Build the ordered `(path, bytes)` member list (excluding the manifest).
pub fn package_members(
    project: &PatternProject,
    extras: &PackageExtras,
) -> Result<Vec<(String, Vec<u8>)>, PattxError> {
    let mut members: Vec<(String, Vec<u8>)> = vec![
        (
            MODEL.into(),
            canonical_json(&ModelEntry {
                project_id: &project.project_id,
                schema_version: &project.schema_version,
                tenant_id: &project.tenant_id,
                revision_id: &project.revision_id,
                parent_revision_id: &project.parent_revision_id,
                status: &project.status,
                name: &project.name,
                garment_models: &project.garment_models,
                extensions: &project.extensions,
            }),
        ),
        (
            MATERIALS.into(),
            canonical_json(&MaterialsEntry {
                schema_version: "pattx-materials/0.1",
                materials: &project.materials,
            }),
        ),
        (
            PROVENANCE.into(),
            canonical_json(&ProvenanceEntry {
                schema_version: "pattx-provenance/0.1",
                project: &project.provenance,
            }),
        ),
        (
            BLOCKS.into(),
            canonical_json(&ListEntry {
                schema_version: "pattx-block-references/0.1",
                items: &extras.block_references,
            }),
        ),
        (
            GRADES.into(),
            canonical_json(&ListEntry {
                schema_version: "pattx-grade-rules/0.1",
                items: &extras.grade_rules,
            }),
        ),
    ];
    for piece in &project.pieces {
        members.push((
            format!("{PIECES_DIR}{}.json", piece.piece_id),
            canonical_json(piece),
        ));
    }
    for (path, value) in [
        (GEN_PLAN, &extras.generation_plan),
        (GEN_REPORT, &extras.generation_report),
        (APPROVAL, &extras.approval_signature),
    ] {
        if let Some(v) = value {
            members.push((path.into(), canonical_json(v)));
        }
    }
    for (name, bytes) in &extras.previews {
        if !safe_preview_name(name) {
            return Err(PattxError::InvalidOption(format!(
                "unsafe preview name '{name}'"
            )));
        }
        members.push((format!("{PREVIEWS_DIR}{name}"), bytes.clone()));
    }
    members.sort_by(|a, b| a.0.cmp(&b.0));
    if members.windows(2).any(|w| w[0].0 == w[1].0) {
        return Err(PattxError::InvalidOption("duplicate member path".into()));
    }
    Ok(members)
}

fn media_type(path: &str) -> &'static str {
    if path.ends_with(".json") {
        MEDIA_JSON
    } else if path.ends_with(".png") {
        "image/png"
    } else if path.ends_with(".svg") {
        "image/svg+xml"
    } else {
        "application/octet-stream"
    }
}

/// Serialise a project into deterministic `.pattx` bytes.
///
/// The project must pass the `saveable` validation gate. The same inputs always
/// produce byte-identical output (fixed entry order, timestamps, permissions,
/// stored entries).
pub fn package_bytes(
    project: &PatternProject,
    extras: &PackageExtras,
    tol: &ToleranceProfile,
    opts: &WriteOptions,
) -> Result<Vec<u8>, PattxError> {
    if !is_rfc3339_utc(&opts.created_at) {
        return Err(PattxError::InvalidOption(
            "created_at must be YYYY-MM-DDTHH:MM:SSZ".into(),
        ));
    }
    let report = validate_project(project, tol);
    if let Some(f) = report.blocking(ValidationLevel::Saveable).next() {
        return Err(PattxError::NotSaveable(format!(
            "{}: {}",
            f.rule_id, f.message
        )));
    }
    let members = package_members(project, extras)?;
    let manifest = Manifest {
        format: PATTX_FORMAT.into(),
        format_version: PATTX_FORMAT_VERSION.into(),
        schema_version: project.schema_version.clone(),
        project_id: project.project_id,
        revision_id: project.revision_id,
        tenant_id: project.tenant_id,
        created_at: opts.created_at.clone(),
        generator: Generator {
            name: "pattern-cad-kernel".into(),
            version: env!("CARGO_PKG_VERSION").into(),
        },
        restriction_labels: project.provenance.restriction_labels.clone(),
        tolerance_profile: tol.reference(),
        entries: members
            .iter()
            .map(|(path, bytes)| ManifestEntry {
                path: path.clone(),
                sha256: sha256_hex(bytes),
                media_type: media_type(path).into(),
                size_bytes: bytes.len() as u64,
            })
            .collect(),
    };
    // Entries are STORED (uncompressed): output then depends only on our bytes,
    // never on a compressor implementation or CPU-specific code paths (D-0012).
    let options = SimpleFileOptions::default()
        .compression_method(CompressionMethod::Stored)
        .last_modified_time(DateTime::default())
        .unix_permissions(0o644)
        // The "version made by" host byte otherwise defaults to the build OS
        // (DOS on Windows), which broke cross-platform byte stability.
        .system(zip::System::Unix);
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    zip.start_file(MANIFEST, options)?;
    zip.write_all(&canonical_json(&manifest))?;
    for (path, bytes) in &members {
        zip.start_file(path.as_str(), options)?;
        zip.write_all(bytes)?;
    }
    Ok(zip.finish()?.into_inner())
}

/// Atomically replace `path` with `bytes`:
/// write a sibling temp file → fsync → verify with `verify` → rename over the
/// target → fsync the directory. On any failure the temp file is removed and
/// the previous file at `path` is untouched.
pub fn write_atomic(
    path: &Path,
    bytes: &[u8],
    verify: impl Fn(&[u8]) -> Result<(), PattxError>,
) -> Result<(), PattxError> {
    let dir = path
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let name = path
        .file_name()
        .ok_or_else(|| PattxError::InvalidOption("path has no file name".into()))?
        .to_string_lossy()
        .into_owned();
    let tmp = dir.join(format!(".{name}.{}.tmp", std::process::id()));
    let result = (|| {
        {
            let mut f = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&tmp)?;
            f.write_all(bytes)?;
            f.sync_all()?;
        }
        let written = std::fs::read(&tmp)?;
        if written != bytes {
            return Err(PattxError::Verification(
                "temp file differs from package bytes".into(),
            ));
        }
        verify(&written)?;
        std::fs::rename(&tmp, path)?;
        #[cfg(unix)]
        std::fs::File::open(dir)?.sync_all()?;
        Ok(())
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

/// Minimal structural verification used until the secure reader (P1-019):
/// every manifest entry exists with matching size and checksum.
pub fn verify_checksums(bytes: &[u8]) -> Result<(), PattxError> {
    use std::io::Read;
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes))?;
    let manifest: Manifest = {
        let mut f = zip.by_name(MANIFEST)?;
        let mut s = Vec::new();
        f.read_to_end(&mut s)?;
        serde_json::from_slice(&s).map_err(|e| PattxError::Verification(e.to_string()))?
    };
    for e in &manifest.entries {
        let mut f = zip.by_name(&e.path)?;
        let mut data = Vec::new();
        f.read_to_end(&mut data)?;
        if data.len() as u64 != e.size_bytes || sha256_hex(&data) != e.sha256 {
            return Err(PattxError::Verification(format!(
                "checksum mismatch for {}",
                e.path
            )));
        }
    }
    Ok(())
}

/// Package and atomically save a project.
pub fn save(
    path: &Path,
    project: &PatternProject,
    extras: &PackageExtras,
    tol: &ToleranceProfile,
    opts: &WriteOptions,
) -> Result<String, PattxError> {
    let bytes = package_bytes(project, extras, tol, opts)?;
    write_atomic(path, &bytes, verify_checksums)?;
    Ok(sha256_hex(&bytes))
}
