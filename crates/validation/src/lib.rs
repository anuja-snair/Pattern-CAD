//! # pattern_validation
//!
//! Validation reports (M1-040): stable rule IDs, severity, affected object
//! IDs, human message and suggested operator action. Validation never
//! silently repairs geometry.
//!
//! Levels (each includes the previous):
//! 1. `editing` — incomplete work allowed; errors visible.
//! 2. `saveable` — package identity and structure valid.
//! 3. `reviewable` — pieces and required semantics complete; loops valid.
//! 4. `production_candidate` — geometry/POM/metadata checks pass.
//! 5. `production_ready` — additionally requires Module 2 validation and a
//!    Pattern SME approval. The kernel never grants it, and a synthetic asset
//!    can never reach it.

use pattern_domain::{
    GrainRotation, PatternPiece, PatternProject, RevisionId, ToleranceProfile, ToleranceProfileRef,
};
use pattern_geometry::{loops::validate_loop, GeometryError, V2};
use serde::Serialize;

/// Stable crate role identifier, used by the architecture conformance check.
pub const CRATE_ROLE: &str = "validation";

/// Engine version recorded on every report.
pub const ENGINE_VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ValidationLevel {
    Editing,
    Saveable,
    Reviewable,
    ProductionCandidate,
    ProductionReady,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    Info,
    Warning,
    Error,
}

/// One validation finding.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct Finding {
    /// Stable rule identifier, e.g. `M1.LOOP.SELF_INTERSECTION`.
    pub rule_id: &'static str,
    pub severity: Severity,
    /// Lowest level this finding prevents (`None` for informational findings).
    pub blocks: Option<ValidationLevel>,
    pub piece_id: Option<String>,
    pub affected_ids: Vec<String>,
    pub message: String,
    pub operator_action: &'static str,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct ValidationReport {
    pub project_id: String,
    pub revision_id: RevisionId,
    pub engine_version: &'static str,
    pub tolerance_profile: ToleranceProfileRef,
    /// Highest level whose checks all pass (never `production_ready`).
    pub achieved_level: ValidationLevel,
    pub findings: Vec<Finding>,
}

impl ValidationReport {
    pub fn passes(&self, level: ValidationLevel) -> bool {
        self.achieved_level >= level
    }

    pub fn blocking(&self, level: ValidationLevel) -> impl Iterator<Item = &Finding> {
        self.findings
            .iter()
            .filter(move |f| f.blocks.is_some_and(|b| b <= level))
    }
}

fn geometry_finding(piece: &PatternPiece, e: &GeometryError) -> Finding {
    use GeometryError as G;
    let pid = Some(piece.piece_id.to_string());
    let (rule_id, blocks, affected, action) = match e {
        G::SelfIntersection { a, b } => (
            "M1.LOOP.SELF_INTERSECTION",
            ValidationLevel::Reviewable,
            vec![a.to_string(), b.to_string()],
            "Move the affected anchors or controls so the perimeter does not cross itself.",
        ),
        G::DegenerateCurve(s) => (
            "M1.SEGMENT.DEGENERATE",
            ValidationLevel::Reviewable,
            vec![s.to_string()],
            "Remove or lengthen the segment.",
        ),
        G::LoopNotClosed { after, .. } => (
            "M1.LOOP.NOT_CLOSED",
            ValidationLevel::Reviewable,
            vec![after.to_string()],
            "Join the segment ends.",
        ),
        G::OrientationMismatch { .. } => (
            "M1.LOOP.ORIENTATION",
            ValidationLevel::Reviewable,
            vec![piece.sew_perimeter.loop_id.to_string()],
            "Correct the declared orientation or reverse the loop.",
        ),
        G::ZeroArea => (
            "M1.LOOP.ZERO_AREA",
            ValidationLevel::Reviewable,
            vec![piece.sew_perimeter.loop_id.to_string()],
            "The perimeter encloses no area; redraw the piece.",
        ),
        G::AnchorInvalidated(a) => (
            "M1.REF.ANCHOR_MISSING",
            ValidationLevel::Saveable,
            vec![a.to_string()],
            "Restore the anchor or reattach the geometry.",
        ),
        G::MissingSegment(s) => (
            "M1.REF.SEGMENT_MISSING",
            ValidationLevel::Saveable,
            vec![s.to_string()],
            "Restore the segment or remove it from the loop.",
        ),
        G::CoordinateBudgetExceeded => (
            "M1.COORD.BUDGET",
            ValidationLevel::Saveable,
            vec![],
            "Coordinates exceed the allowed range; check units on import.",
        ),
        G::BudgetExceeded(_) => (
            "M1.RESOURCE.BUDGET",
            ValidationLevel::Saveable,
            vec![],
            "Geometry is too complex for this validation profile; simplify the piece.",
        ),
        G::UndefinedTangent(_)
        | G::ParameterOutOfRange(_)
        | G::LengthOutOfRange(_)
        | G::NonFinite => (
            "M1.GEOM.NUMERIC",
            ValidationLevel::Reviewable,
            vec![],
            "Check the affected curve for coincident control points.",
        ),
    };
    Finding {
        rule_id,
        severity: Severity::Error,
        blocks: Some(blocks),
        piece_id: pid,
        affected_ids: affected,
        message: e.to_string(),
        operator_action: action,
    }
}

fn piece_findings(piece: &PatternPiece, tol: &ToleranceProfile, out: &mut Vec<Finding>) {
    let loop_errors = validate_loop(piece, &piece.sew_perimeter, tol);
    let loop_ok = loop_errors.is_empty();
    for e in loop_errors {
        out.push(geometry_finding(piece, &e));
    }
    // Derived cutting line (ADR-0003): only meaningful on a valid sewing line.
    if loop_ok {
        let cut = pattern_geometry::offset::cut_line(piece, tol).and_then(|c| {
            c.map(|c| pattern_geometry::offset::polygon_self_intersects(&c))
                .transpose()
        });
        match cut {
            Ok(Some(true)) => out.push(Finding {
                rule_id: "M1.CUT_LINE.SELF_INTERSECTION",
                severity: Severity::Error,
                blocks: Some(ValidationLevel::Reviewable),
                piece_id: Some(piece.piece_id.to_string()),
                affected_ids: vec![piece.sew_perimeter.loop_id.to_string()],
                message: "the cutting line derived from the seam allowances crosses itself".into(),
                operator_action: "Reduce the seam allowance where the cutting line folds over (tight inward curves or sharp corners).",
            }),
            Ok(_) => {}
            Err(e) => out.push(geometry_finding(piece, &e)),
        }
    }
    let g = &piece.grain;
    let grain_len = (V2::from(g.end) - V2::from(g.start)).norm();
    if tol.is_degenerate_length(grain_len) {
        out.push(Finding {
            rule_id: "M1.GRAIN.DEGENERATE",
            severity: Severity::Error,
            blocks: Some(ValidationLevel::Reviewable),
            piece_id: Some(piece.piece_id.to_string()),
            affected_ids: vec![],
            message: "grain line has no length".into(),
            operator_action: "Draw the grain line with two distinct points.",
        });
    }
    if g.rotation_policy == GrainRotation::Free {
        out.push(Finding {
            rule_id: "M1.GRAIN.FREE_ROTATION",
            severity: Severity::Warning,
            blocks: None,
            piece_id: Some(piece.piece_id.to_string()),
            affected_ids: vec![],
            message: "grain allows free rotation".into(),
            operator_action: "Confirm free rotation is intended for this material.",
        });
    }
}

/// Validate a project against a tolerance profile. Deterministic: findings are
/// sorted, and the same inputs always produce an identical report.
pub fn validate_project(project: &PatternProject, tol: &ToleranceProfile) -> ValidationReport {
    let mut findings = Vec::new();
    if let Err(e) = tol.validate() {
        findings.push(Finding {
            rule_id: "M1.TOLERANCE.INVALID",
            severity: Severity::Error,
            blocks: Some(ValidationLevel::Saveable),
            piece_id: None,
            affected_ids: vec![tol.profile_id.to_string()],
            message: e.to_string(),
            operator_action: "Select a valid tolerance profile.",
        });
    }
    match project.check_integrity() {
        Err(e) => findings.push(Finding {
            rule_id: "M1.MODEL.INTEGRITY",
            severity: Severity::Error,
            blocks: Some(ValidationLevel::Saveable),
            piece_id: None,
            affected_ids: vec![],
            message: e.to_string(),
            operator_action: "Repair the referenced identifiers before saving.",
        }),
        Ok(()) => {
            for piece in &project.pieces {
                piece_findings(piece, tol, &mut findings);
            }
        }
    }
    if project.is_synthetic() {
        findings.push(Finding {
            rule_id: "M1.RESTRICTION.SYNTHETIC",
            severity: Severity::Info,
            blocks: Some(ValidationLevel::ProductionReady),
            piece_id: None,
            affected_ids: vec![project.project_id.to_string()],
            message: "SYNTHETIC_NOT_FOR_PRODUCTION: pipeline test data".into(),
            operator_action: "Synthetic assets can never be released for production.",
        });
    }
    findings.sort();
    findings.dedup();
    let lowest_block = findings
        .iter()
        .filter_map(|f| f.blocks)
        .min()
        .unwrap_or(ValidationLevel::ProductionReady);
    // production_ready is never granted by the kernel (SME approval required).
    let achieved = match lowest_block {
        ValidationLevel::Editing | ValidationLevel::Saveable => ValidationLevel::Editing,
        ValidationLevel::Reviewable => ValidationLevel::Saveable,
        ValidationLevel::ProductionCandidate => ValidationLevel::Reviewable,
        ValidationLevel::ProductionReady => ValidationLevel::ProductionCandidate,
    };
    ValidationReport {
        project_id: project.project_id.to_string(),
        revision_id: project.revision_id,
        engine_version: ENGINE_VERSION,
        tolerance_profile: tol.reference(),
        achieved_level: achieved,
        findings,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use pattern_domain::synthetic::Fx;
    use pattern_domain::Point2;

    fn tol() -> ToleranceProfile {
        ToleranceProfile::synthetic_dev()
    }

    #[test]
    fn synthetic_project_is_production_candidate_but_never_ready() {
        let p = Fx::new("val").project();
        let r = validate_project(&p, &tol());
        assert_eq!(r.achieved_level, ValidationLevel::ProductionCandidate);
        assert!(!r.passes(ValidationLevel::ProductionReady));
        assert!(r
            .findings
            .iter()
            .any(|f| f.rule_id == "M1.RESTRICTION.SYNTHETIC"));
        assert_eq!(r.blocking(ValidationLevel::ProductionCandidate).count(), 0);
    }

    fn with_allowance(p: &mut PatternProject, w: f64) {
        for piece in &mut p.pieces {
            piece.seam_allowances = piece
                .sew_perimeter
                .segment_ids
                .iter()
                .map(|s| pattern_domain::SeamAllowance {
                    segment_id: *s,
                    width_mm: w,
                })
                .collect();
            piece.normalise();
            piece.check_integrity().unwrap();
        }
    }

    #[test]
    fn seam_allowances_produce_a_valid_enclosing_cut_line() {
        let mut p = Fx::new("val-sa").project();
        with_allowance(&mut p, 10.0);
        let r = validate_project(&p, &tol());
        assert_eq!(
            r.achieved_level,
            ValidationLevel::ProductionCandidate,
            "{:?}",
            r.findings
        );
        let piece = &p.pieces[0];
        let cut = pattern_geometry::offset::cut_line(piece, &tol())
            .unwrap()
            .unwrap();
        let sew = pattern_geometry::loops::loop_signed_area(piece, &piece.sew_perimeter, &tol())
            .unwrap()
            .abs();
        let cut_area = pattern_geometry::offset::polygon_area(&cut);
        // Outward offset of a convex-ish 300 x 1000 panel by 10 mm adds roughly perimeter x 10.
        assert!(
            cut_area > sew + 20_000.0 && cut_area < sew + 30_000.0,
            "{sew} {cut_area}"
        );
        // Zero allowance reproduces the sewing line area.
        with_allowance(&mut p, 0.0);
        let cut0 = pattern_geometry::offset::cut_line(&p.pieces[0], &tol())
            .unwrap()
            .unwrap();
        assert!((pattern_geometry::offset::polygon_area(&cut0) - sew).abs() < 50.0);
        // No allowances: no cut line.
        let q = Fx::new("val-sa").project();
        assert!(pattern_geometry::offset::cut_line(&q.pieces[0], &tol())
            .unwrap()
            .is_none());
    }

    #[test]
    fn self_intersection_blocks_reviewable() {
        let mut p = Fx::new("val2").project();
        let piece = &mut p.pieces[0];
        let ids: Vec<_> = piece
            .anchors
            .iter()
            .filter(|a| matches!(a.semantic_code.as_deref(), Some("corner_b" | "corner_c")))
            .map(|a| (a.anchor_id, a.position))
            .collect();
        piece.anchor_mut(ids[0].0).unwrap().position = ids[1].1;
        piece.anchor_mut(ids[1].0).unwrap().position = ids[0].1;
        let r = validate_project(&p, &tol());
        assert_eq!(r.achieved_level, ValidationLevel::Saveable);
        let f = r.blocking(ValidationLevel::Reviewable).next().unwrap();
        assert_eq!(f.rule_id, "M1.LOOP.SELF_INTERSECTION");
        assert_eq!(f.affected_ids.len(), 2);
        assert!(!f.operator_action.is_empty());
    }

    #[test]
    fn integrity_failure_blocks_saveable() {
        let mut p = Fx::new("val3").project();
        p.pieces.reverse();
        let r = validate_project(&p, &tol());
        assert_eq!(r.achieved_level, ValidationLevel::Editing);
        assert_eq!(r.findings[0].rule_id, "M1.MODEL.INTEGRITY");
    }

    #[test]
    fn degenerate_grain_and_free_rotation() {
        let mut p = Fx::new("val4").project();
        let start = p.pieces[0].grain.start;
        p.pieces[0].grain.end = start;
        p.pieces[1].grain.rotation_policy = GrainRotation::Free;
        let r = validate_project(&p, &tol());
        assert!(r
            .findings
            .iter()
            .any(|f| f.rule_id == "M1.GRAIN.DEGENERATE"));
        assert!(r
            .findings
            .iter()
            .any(|f| f.rule_id == "M1.GRAIN.FREE_ROTATION" && f.blocks.is_none()));
        assert_eq!(r.achieved_level, ValidationLevel::Saveable);
    }

    #[test]
    fn report_is_deterministic_and_serialisable() {
        let mut p = Fx::new("val5").project();
        p.pieces[1].anchors[0].position = Point2::new(10_000.0, 10_000.0).unwrap();
        let a = serde_json::to_string(&validate_project(&p, &tol())).unwrap();
        let b = serde_json::to_string(&validate_project(&p, &tol())).unwrap();
        assert_eq!(a, b);
        assert!(a.contains("\"achieved_level\""));
    }
}
