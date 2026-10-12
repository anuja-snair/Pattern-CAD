//! # pattern_cli — headless kernel tool for services (P1-034)
//!
//! The SaaS control plane never interprets geometry itself (M4-070). It asks
//! this tool, built from the same kernel crates as the desktop, whether an
//! uploaded `.pattx` package is valid, and records the answer.
//!
//! * `verify <path>` — open with the hostile-input reader and default budgets,
//!   print one JSON line (`VerifyOutcome`). Exit 0 when the package opened,
//!   2 when it was rejected, 64 on usage errors.
//! * `synthetic-package --tenant T --project P --revision R [--parent Q] --out F`
//!   — write the mock trouser base re-identified for tests and demos. Always
//!   labelled `SYNTHETIC_NOT_FOR_PRODUCTION`.
//! * `validate-plan-synthetic <plan.json>` — Module 2 `validate_plan` against the
//!   synthetic world (registries, block, recipe, rules, body profile, style).
//!   Used by the AI evaluation suite to measure plan acceptance (P1-040).

pub mod draft;

use pattern_domain::{ProjectId, RevisionId, TenantId, ToleranceProfile, ToleranceRegistry};
use pattern_pattx::{open_bytes, package_bytes, PackageExtras, ReadLimits, WriteOptions};
use pattern_validation::ValidationLevel;
use serde::Serialize;

/// Stable crate role identifier, used by the architecture conformance check.
pub const CRATE_ROLE: &str = "cli";
pub const OUTCOME_SCHEMA: &str = "pattern-kernel-verify/0.1";

#[derive(Debug, Serialize, PartialEq)]
pub struct VerifyOutcome {
    pub schema_version: &'static str,
    pub ok: bool,
    pub engine_version: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub package: Option<PackageSummary>,
}

#[derive(Debug, Serialize, PartialEq)]
pub struct PackageSummary {
    pub format_version: String,
    pub schema_version: String,
    pub tenant_id: String,
    pub project_id: String,
    pub revision_id: String,
    pub parent_revision_id: Option<String>,
    pub restriction_labels: Vec<String>,
    pub tolerance_profile: String,
    pub generator: String,
    pub achieved_level: ValidationLevel,
    pub error_findings: usize,
    pub warning_findings: usize,
    /// Production-candidate report (P1-051): geometry + POM + seams + metadata.
    pub production: pattern_generation::ProductionReport,
}

pub fn verify(bytes: &[u8]) -> VerifyOutcome {
    let engine_version = pattern_validation::ENGINE_VERSION;
    match open_bytes(
        bytes,
        &ReadLimits::default(),
        &ToleranceRegistry::with_builtin(),
    ) {
        Err(e) => VerifyOutcome {
            schema_version: OUTCOME_SCHEMA,
            ok: false,
            engine_version,
            error: Some(e.to_string()),
            package: None,
        },
        Ok(p) => {
            let count = |s| p.report.findings.iter().filter(|f| f.severity == s).count();
            let m = &p.manifest;
            VerifyOutcome {
                schema_version: OUTCOME_SCHEMA,
                ok: true,
                engine_version,
                error: None,
                package: Some(PackageSummary {
                    format_version: m.format_version.clone(),
                    schema_version: m.schema_version.clone(),
                    tenant_id: m.tenant_id.to_string(),
                    project_id: m.project_id.to_string(),
                    revision_id: m.revision_id.to_string(),
                    parent_revision_id: p.project.parent_revision_id.map(|r| r.to_string()),
                    restriction_labels: m
                        .restriction_labels
                        .iter()
                        .map(|l| l.to_string())
                        .collect(),
                    tolerance_profile: format!(
                        "{}@{}",
                        m.tolerance_profile.profile_id, m.tolerance_profile.version
                    ),
                    generator: format!("{}/{}", m.generator.name, m.generator.version),
                    achieved_level: p.report.achieved_level,
                    error_findings: count(pattern_validation::Severity::Error),
                    warning_findings: count(pattern_validation::Severity::Warning),
                    production: {
                        let registry = ToleranceRegistry::with_builtin();
                        let tol = registry
                            .resolve(&m.tolerance_profile)
                            .expect("reader resolved the profile");
                        let (poms, seams) = pattern_generation::phase1_catalogues(&p.project);
                        pattern_generation::production_report(&p.project, tol, &poms, &seams)
                    },
                }),
            }
        }
    }
}

/// Mock trouser base re-identified into the given tenant/project/revision.
pub fn synthetic_package(
    tenant: TenantId,
    project: ProjectId,
    revision: RevisionId,
    parent: Option<RevisionId>,
    created_at: &str,
) -> Result<Vec<u8>, String> {
    let mut p = pattern_mtm::synthetic::mock_trouser_base();
    p.tenant_id = tenant;
    p.project_id = project;
    p.revision_id = revision;
    p.parent_revision_id = parent;
    package_bytes(
        &p,
        &PackageExtras::default(),
        &ToleranceProfile::synthetic_dev(),
        &WriteOptions {
            created_at: created_at.into(),
        },
    )
    .map_err(|e| e.to_string())
}

pub const PLAN_CHECK_SCHEMA: &str = "pattern-kernel-plan-check/0.1";

#[derive(Debug, Serialize, PartialEq)]
pub struct PlanCheck {
    pub schema_version: &'static str,
    pub valid: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parse_error: Option<String>,
    pub errors: Vec<pattern_generation::PlanIssue>,
    pub clarifications: Vec<pattern_generation::PlanIssue>,
}

fn parse_failure(e: impl std::fmt::Display) -> PlanCheck {
    PlanCheck {
        schema_version: PLAN_CHECK_SCHEMA,
        valid: false,
        parse_error: Some(e.to_string()),
        errors: vec![],
        clarifications: vec![],
    }
}

/// Independent Module 2 validation of a proposed plan (synthetic catalogue only).
pub fn validate_plan_synthetic(json: &[u8]) -> PlanCheck {
    validate_plan_synthetic_with(json, None)
}

/// As [`validate_plan_synthetic`], with the confirmed body profile and style
/// the plan was made for (JSON); defaults to the synthetic fixtures.
pub fn validate_plan_synthetic_with(json: &[u8], inputs: Option<(&[u8], &[u8])>) -> PlanCheck {
    let plan: pattern_generation::PatternGenerationPlan = match serde_json::from_slice(json) {
        Ok(p) => p,
        Err(e) => return parse_failure(e),
    };
    let (body, style) = match inputs {
        None => (
            pattern_mtm::synthetic::body_profile(),
            pattern_mtm::synthetic::style_spec(),
        ),
        Some((b, s)) => match (serde_json::from_slice(b), serde_json::from_slice(s)) {
            (Ok(b), Ok(s)) => (b, s),
            (Err(e), _) | (_, Err(e)) => return parse_failure(e),
        },
    };
    let world = pattern_generation::fixture::SyntheticWorld::new();
    let report = pattern_generation::validate_plan(&plan, &body, &style, &world.catalogues());
    PlanCheck {
        schema_version: PLAN_CHECK_SCHEMA,
        valid: report.is_valid(),
        parse_error: None,
        errors: report.errors,
        clarifications: report.clarifications,
    }
}

/// `dxf-inspect`: parse untrusted DXF and inspect it under an explicit policy.
pub fn dxf_inspect(
    bytes: &[u8],
    units: Option<pattern_domain::units::boundary::LengthUnit>,
) -> Result<pattern_interchange::InspectionReport, String> {
    let doc = pattern_interchange::parse(bytes, &pattern_interchange::DxfLimits::default())
        .map_err(|e| e.to_string())?;
    Ok(pattern_interchange::inspect(
        &doc,
        pattern_interchange::ImportPolicy {
            units,
            grouping: pattern_interchange::Grouping::ByBlock,
        },
        &pattern_interchange::pcad_neutral(),
    ))
}

/// `dxf-export`: open a `.pattx` (kernel reader), export with PCAD-NEUTRAL and
/// verify by round trip. Returns the DXF bytes and the round-trip report.
pub fn dxf_export(pattx: &[u8]) -> Result<(Vec<u8>, pattern_interchange::RoundTripReport), String> {
    let opened = open_bytes(
        pattx,
        &ReadLimits::default(),
        &ToleranceRegistry::with_builtin(),
    )
    .map_err(|e| e.to_string())?;
    let registry = ToleranceRegistry::with_builtin();
    let tol = registry
        .resolve(&opened.manifest.tolerance_profile)
        .map_err(|e| e.to_string())?;
    pattern_interchange::round_trip(&opened.project, tol, &pattern_interchange::pcad_neutral())
        .map_err(|e| e.to_string())
}

fn now_s() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// `sync <dir> <tenant> <project> <op> …` — drives the desktop sync queue
/// (P1-053) for headless hosts and end-to-end tests. The caller does HTTP.
pub fn sync_command(args: &[String]) -> Result<serde_json::Value, String> {
    use pattern_sync::{PushOutcome, RemoteRevision, SyncStore};
    let [dir, tenant, project, op, rest @ ..] = args else {
        return Err("usage".into());
    };
    let mut s =
        SyncStore::open(std::path::Path::new(dir), tenant, project).map_err(|e| e.to_string())?;
    let read = |p: &String| std::fs::read(p).map_err(|e| e.to_string());
    let v = match (op.as_str(), rest) {
        ("enqueue", [file, more @ ..]) => {
            let resolves: Vec<String> = more
                .first()
                .map(|r| {
                    r.split(',')
                        .filter(|x| !x.is_empty())
                        .map(String::from)
                        .collect()
                })
                .unwrap_or_default();
            serde_json::to_value(
                s.enqueue(&read(file)?, &resolves, now_s())
                    .map_err(|e| e.to_string())?,
            )
        }
        ("next", [out]) => match s.next_push(now_s()).map_err(|e| e.to_string())? {
            None => Ok(serde_json::Value::Null),
            Some(req) => {
                std::fs::write(out, &req.bytes).map_err(|e| e.to_string())?;
                Ok(serde_json::json!({
                    "revision_id": req.revision_id, "sha256": req.sha256, "expected_parent": req.expected_parent,
                    "resolves": req.resolves, "attempt": req.attempt, "project_id": req.project_id,
                }))
            }
        },
        ("complete", [rev, outcome]) => {
            let o: PushOutcome =
                serde_json::from_slice(&read(outcome)?).map_err(|e| e.to_string())?;
            serde_json::to_value(s.complete(rev, o, now_s()).map_err(|e| e.to_string())?)
        }
        ("remote", [state]) => {
            #[derive(serde::Deserialize)]
            struct Page {
                revisions: Vec<RemoteRevisionWire>,
                heads: Vec<String>,
                cursor: Option<String>,
            }
            #[derive(serde::Deserialize)]
            struct RemoteRevisionWire {
                revision_id: String,
                parent_revision_id: Option<String>,
                artifact_sha256: String,
                status: String,
            }
            let p: Page = serde_json::from_slice(&read(state)?).map_err(|e| e.to_string())?;
            let revs: Vec<RemoteRevision> = p
                .revisions
                .into_iter()
                .map(|r| RemoteRevision {
                    revision_id: r.revision_id,
                    parent_revision_id: r.parent_revision_id,
                    sha256: r.artifact_sha256,
                    status: r.status,
                })
                .collect();
            s.apply_remote(&revs, &p.heads, p.cursor)
                .map_err(|e| e.to_string())?;
            serde_json::to_value(s.status())
        }
        ("cache", [rev, file]) => {
            s.cache_remote(rev, &read(file)?)
                .map_err(|e| e.to_string())?;
            serde_json::to_value(s.status())
        }
        ("status", []) => serde_json::to_value(s.status()),
        _ => return Err("unknown sync operation".into()),
    };
    v.map_err(|e| e.to_string())
}
