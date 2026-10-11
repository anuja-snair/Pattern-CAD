//! Production-candidate validation report (P1-051; M1-040, M2-100, M4-040).
//!
//! One report combining Module 1 geometry validation, Module 2 POMs and seam
//! pairs, and production metadata. A revision may only be released to
//! production when this report says `candidate` — and a Pattern SME approves.
//! POM targets and seam tolerances are SME authority: without them values are
//! reported as `not_assessed`, never invented.

use pattern_domain::{FeatureKind, PatternProject, ToleranceProfile};
use pattern_mtm::authority::Authority;
use pattern_mtm::pom::{measure, PomDefinition};
use pattern_mtm::seam::{measure_side, SeamPairDefinition};
use pattern_validation::{validate_project, Severity, ValidationLevel};
use serde::Serialize;

pub const PRODUCTION_REPORT_SCHEMA: &str = "production-candidate-report/0.1";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Assessment {
    Within,
    Outside,
    /// No SME-approved target/tolerance exists; value reported only.
    NotAssessed,
    /// Could not be measured (see `error`).
    Failed,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct GeometryFinding {
    pub rule_id: &'static str,
    pub severity: Severity,
    pub blocks: Option<ValidationLevel>,
    pub piece_id: Option<String>,
    pub message: String,
    pub operator_action: &'static str,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PomResult {
    pub code: String,
    pub label: String,
    pub piece_code: String,
    pub value_mm: Option<f64>,
    pub expected_mm: Option<f64>,
    pub tolerance_mm: Option<f64>,
    pub authority: Authority,
    pub assessment: Assessment,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct SeamResult {
    pub code: String,
    pub label: String,
    pub a_piece: String,
    pub b_piece: String,
    pub a_length_mm: Option<f64>,
    pub b_length_mm: Option<f64>,
    pub difference_mm: Option<f64>,
    pub a_notches: Option<usize>,
    pub b_notches: Option<usize>,
    pub tolerance_mm: Option<f64>,
    pub assessment: Assessment,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ProductionReport {
    pub schema_version: &'static str,
    pub project_id: String,
    pub revision_id: String,
    pub engine_version: &'static str,
    pub tolerance_profile: String,
    pub restriction_labels: Vec<String>,
    pub achieved_level: ValidationLevel,
    pub geometry: Vec<GeometryFinding>,
    pub poms: Vec<PomResult>,
    pub seams: Vec<SeamResult>,
    /// Reasons the revision is not a production candidate.
    pub blocking: Vec<String>,
    /// Visible, non-blocking issues for the SME (e.g. unassessed values).
    pub warnings: Vec<String>,
    /// True only when geometry reaches production_candidate and nothing blocks.
    pub candidate: bool,
}

fn assess(value: f64, expected: Option<f64>, tol: Option<f64>, authority: Authority) -> Assessment {
    match (expected, tol) {
        (Some(e), Some(t)) if authority == Authority::SmeApproved => {
            if (value - e).abs() <= t {
                Assessment::Within
            } else {
                Assessment::Outside
            }
        }
        _ => Assessment::NotAssessed,
    }
}

/// Build the report. `poms`/`seams` are the applicable catalogues; empty
/// catalogues are reported as a warning (no silent pass).
pub fn production_report(
    project: &PatternProject,
    tol: &ToleranceProfile,
    poms: &[PomDefinition],
    seams: &[SeamPairDefinition],
) -> ProductionReport {
    let v = validate_project(project, tol);
    let mut blocking = Vec::new();
    let mut warnings = Vec::new();
    for f in v.blocking(ValidationLevel::ProductionCandidate) {
        blocking.push(format!("{}: {}", f.rule_id, f.message));
    }
    // Production metadata (M1-040: identity, material, quantity, grain, notches).
    for pc in &project.pieces {
        if pc.name.trim().is_empty() {
            blocking.push(format!("piece {}: name is empty", pc.piece_code));
        }
        if pc.cut_quantity == 0 {
            blocking.push(format!("piece {}: cut quantity is 0", pc.piece_code));
        }
        if !project
            .materials
            .iter()
            .any(|m| m.material_id == pc.material_ref)
        {
            blocking.push(format!("piece {}: material is not defined", pc.piece_code));
        }
    }
    let mut pom_results = Vec::new();
    if poms.is_empty() {
        warnings.push("no POM catalogue applies to this garment (SME-0004)".into());
    }
    for d in poms {
        let (value, error) = match measure(project, d, tol) {
            Ok(x) => (Some(x), None),
            Err(e) => (None, Some(e.to_string())),
        };
        let assessment = match value {
            None => Assessment::Failed,
            Some(x) => assess(x, d.expected_mm, d.tolerance_mm, d.authority),
        };
        match assessment {
            Assessment::Failed => blocking.push(format!("POM {} could not be measured", d.code)),
            Assessment::Outside => {
                blocking.push(format!("POM {} is outside its approved tolerance", d.code))
            }
            Assessment::NotAssessed => {}
            Assessment::Within => {}
        }
        pom_results.push(PomResult {
            code: d.code.clone(),
            label: d.label.clone(),
            piece_code: d.piece_code.clone(),
            value_mm: value,
            expected_mm: d.expected_mm,
            tolerance_mm: d.tolerance_mm,
            authority: d.authority,
            assessment,
            error,
        });
    }
    let unassessed = pom_results
        .iter()
        .filter(|r| r.assessment == Assessment::NotAssessed)
        .count();
    if unassessed > 0 {
        warnings.push(format!(
            "{unassessed} POM(s) measured but not assessed: no SME-approved targets (SME-0004)"
        ));
    }
    if seams.is_empty() {
        warnings.push("no seam-pair catalogue applies to this garment (SME-0007)".into());
    }
    let mut seam_results = Vec::new();
    for s in seams {
        let a = measure_side(project, &s.code, &s.a, tol);
        let b = measure_side(project, &s.code, &s.b, tol);
        let mut notes = Vec::new();
        let (assessment, diff) = match (&a, &b) {
            (Ok(x), Ok(y)) => {
                let d = x.length_mm - y.length_mm;
                if x.notches != y.notches {
                    blocking.push(format!(
                        "seam {}: unmatched notches ({} vs {})",
                        s.code, x.notches, y.notches
                    ));
                    notes.push("unmatched notches".into());
                }
                let a = match s.tolerance_mm {
                    Some(t) if s.authority == Authority::SmeApproved => {
                        if d.abs() <= t {
                            Assessment::Within
                        } else {
                            blocking.push(format!(
                                "seam {}: length mismatch {d:.3} mm exceeds approved tolerance",
                                s.code
                            ));
                            Assessment::Outside
                        }
                    }
                    _ => Assessment::NotAssessed,
                };
                (a, Some(d))
            }
            _ => {
                for e in [a.as_ref().err(), b.as_ref().err()].into_iter().flatten() {
                    notes.push(e.to_string());
                }
                blocking.push(format!("seam {} could not be walked", s.code));
                (Assessment::Failed, None)
            }
        };
        seam_results.push(SeamResult {
            code: s.code.clone(),
            label: s.label.clone(),
            a_piece: s.a.piece_code.clone(),
            b_piece: s.b.piece_code.clone(),
            a_length_mm: a.as_ref().ok().map(|x| x.length_mm),
            b_length_mm: b.as_ref().ok().map(|x| x.length_mm),
            difference_mm: diff,
            a_notches: a.as_ref().ok().map(|x| x.notches),
            b_notches: b.as_ref().ok().map(|x| x.notches),
            tolerance_mm: s.tolerance_mm,
            assessment,
            notes,
        });
    }
    let unassessed = seam_results
        .iter()
        .filter(|r| r.assessment == Assessment::NotAssessed)
        .count();
    if unassessed > 0 {
        warnings.push(format!("{unassessed} seam pair(s) walked but not assessed: no SME-approved tolerance (SME-0001)"));
    }
    if project.is_synthetic() {
        warnings.push("SYNTHETIC_NOT_FOR_PRODUCTION: can never be released to production".into());
    }
    let geometry = v
        .findings
        .iter()
        .map(|f| GeometryFinding {
            rule_id: f.rule_id,
            severity: f.severity,
            blocks: f.blocks,
            piece_id: f.piece_id.clone(),
            message: f.message.clone(),
            operator_action: f.operator_action,
        })
        .collect();
    let candidate = v.passes(ValidationLevel::ProductionCandidate) && blocking.is_empty();
    ProductionReport {
        schema_version: PRODUCTION_REPORT_SCHEMA,
        project_id: project.project_id.to_string(),
        revision_id: project.revision_id.to_string(),
        engine_version: pattern_validation::ENGINE_VERSION,
        tolerance_profile: format!("{}@{}", tol.profile_id, tol.version),
        restriction_labels: project
            .provenance
            .restriction_labels
            .iter()
            .map(ToString::to_string)
            .collect(),
        achieved_level: v.achieved_level,
        geometry,
        poms: pom_results,
        seams: seam_results,
        blocking,
        warnings,
        candidate,
    }
}

/// Catalogues that apply in Phase 1: only the synthetic ones, only for
/// synthetic projects. Real catalogues arrive with SME-approved definitions.
pub fn phase1_catalogues(
    project: &PatternProject,
) -> (Vec<PomDefinition>, Vec<SeamPairDefinition>) {
    if project.is_synthetic() {
        (
            pattern_mtm::pom::synthetic_poms(),
            pattern_mtm::seam::synthetic_seam_pairs(),
        )
    } else {
        (vec![], vec![])
    }
}

/// Number of notch features (used by tests and summaries).
pub fn notch_count(project: &PatternProject) -> usize {
    project
        .pieces
        .iter()
        .flat_map(|p| &p.features)
        .filter(|f| f.kind == FeatureKind::Notch)
        .count()
}
