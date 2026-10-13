//! `pattern-kernel draft`: evaluate a draft into a verified `.pattx`, a report
//! and an optional SVG drawing (SPIKE-001). The SVG is a view only; the
//! package is the canonical output.

use pattern_domain::{
    AnchorRef, FeatureKind, PatternPiece, PatternProject, SegmentGeometry, SegmentRole,
    ToleranceProfile,
};
use pattern_geometry::{offset::cut_line, Curve};
use pattern_pattx::{open_bytes, package_bytes, PackageExtras, ReadLimits, WriteOptions};
use std::fmt::Write as _;

pub struct DraftOutput {
    pub pattx: Vec<u8>,
    pub report: pattern_draft::DraftReport,
    pub project: PatternProject,
}

pub fn draft(source: &[u8], inputs: &[u8], created_at: &str) -> Result<DraftOutput, String> {
    if source.len() > pattern_draft::lang::MAX_SOURCE_BYTES {
        return Err("draft source too large".into());
    }
    let src = std::str::from_utf8(source).map_err(|_| "draft source is not UTF-8".to_string())?;
    let inputs = pattern_draft::parse_inputs(inputs).map_err(|e| e.to_string())?;
    let (project, report) = pattern_draft::run(src, &inputs, &pattern_draft::Identity::default())
        .map_err(|e| e.to_string())?;
    let tol = ToleranceProfile::synthetic_dev();
    let pattx = package_bytes(
        &project,
        &PackageExtras::default(),
        &tol,
        &WriteOptions {
            created_at: created_at.into(),
        },
    )
    .map_err(|e| e.to_string())?;
    // Re-open through the secure reader: what we hand out must verify.
    open_bytes(
        &pattx,
        &ReadLimits::default(),
        &pattern_domain::ToleranceRegistry::with_builtin(),
    )
    .map_err(|e| e.to_string())?;
    Ok(DraftOutput {
        pattx,
        report,
        project,
    })
}

#[derive(Clone, Copy)]
struct Bounds {
    min_x: f64,
    min_y: f64,
    max_x: f64,
    max_y: f64,
}

fn piece_bounds(p: &PatternPiece) -> Bounds {
    let mut b = Bounds {
        min_x: f64::INFINITY,
        min_y: f64::INFINITY,
        max_x: f64::NEG_INFINITY,
        max_y: f64::NEG_INFINITY,
    };
    let mut add = |x: f64, y: f64| {
        b.min_x = b.min_x.min(x);
        b.min_y = b.min_y.min(y);
        b.max_x = b.max_x.max(x);
        b.max_y = b.max_y.max(y);
    };
    for a in &p.anchors {
        add(a.position.x(), a.position.y());
    }
    if let Ok(Some(cut)) = cut_line(p, &ToleranceProfile::synthetic_dev()) {
        for q in cut {
            add(q.x, q.y);
        }
    }
    for s in &p.segments {
        if let SegmentGeometry::CubicBezier {
            control_1,
            control_2,
        } = s.geometry
        {
            add(control_1.x(), control_1.y());
            add(control_2.x(), control_2.y());
        }
    }
    b
}

/// Sub-points created by the engine when fitting offsets (`<point>_s<n>`).
fn is_generated(code: Option<&str>) -> bool {
    code.and_then(|c| c.rsplit_once("_s"))
        .is_some_and(|(_, n)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

/// Pieces side by side at 1:1 in millimetres, y up mapped to SVG y down.
/// Zoom at which the editor's display list is flattened (fine enough to zoom in 2×).
pub const EDITOR_DISPLAY_ZOOM: f64 = 2.0;

/// Display list (model-space polylines, named anchors, cut lines) for the
/// pattern editor (SPIKE-006). Anchors carry the draft's point names.
pub fn display(project: &PatternProject) -> String {
    let list = pattern_view::display::display_list(
        project,
        &ToleranceProfile::synthetic_dev(),
        EDITOR_DISPLAY_ZOOM,
    );
    format!("{}\n", serde_json::to_string(&list).expect("serialisable"))
}

pub fn svg(project: &PatternProject, title: &str, notice: &str, labels: bool) -> String {
    const MARGIN: f64 = 40.0;
    const GAP: f64 = 80.0;
    const HEADER: f64 = 60.0;
    // Garment-model order (the draft's order), not ID order.
    let mut pieces: Vec<&PatternPiece> = project.pieces.iter().collect();
    if let Some(m) = project.garment_models.first() {
        pieces.sort_by_key(|p| {
            m.piece_ids
                .iter()
                .position(|id| *id == p.piece_id)
                .unwrap_or(usize::MAX)
        });
    }
    let bounds: Vec<Bounds> = pieces.iter().map(|p| piece_bounds(p)).collect();
    // One vertical datum for all pieces so shared construction levels line up.
    let max_y = bounds
        .iter()
        .map(|b| b.max_y)
        .fold(f64::NEG_INFINITY, f64::max);
    let min_y = bounds.iter().map(|b| b.min_y).fold(f64::INFINITY, f64::min);
    let height = max_y - min_y;
    let mut offsets = Vec::new();
    let mut x = MARGIN;
    for b in &bounds {
        offsets.push(x - b.min_x);
        x += (b.max_x - b.min_x) + GAP;
    }
    let width = x - GAP + MARGIN;
    let total_h = height + 2.0 * MARGIN + HEADER + 40.0;
    let top = MARGIN + HEADER;
    let mut s = String::new();
    let _ = write!(
        s,
        r##"<svg xmlns="http://www.w3.org/2000/svg" width="{w:.1}mm" height="{h:.1}mm" viewBox="0 0 {w:.3} {h:.3}">
<style>
.outline{{fill:#f4efe6;stroke:#1d1d1f;stroke-width:1.2}}
.cut{{fill:#f4efe6;stroke:#1d1d1f;stroke-width:1.4}}
.sew{{fill:none;stroke:#6b6b6b;stroke-width:0.8;stroke-dasharray:6 4}}
.internal{{fill:none;stroke:#2f6f4e;stroke-width:0.8;stroke-dasharray:8 5}}
.dart{{fill:none;stroke:#b3261e;stroke-width:1}}
.grain{{fill:none;stroke:#2b59c3;stroke-width:0.9}}
.notch{{fill:#b3261e}}
.pt{{fill:#1d1d1f}}
.lbl{{font:9px sans-serif;fill:#444}}
.title{{font:bold 18px sans-serif;fill:#1d1d1f}}
.notice{{font:bold 12px sans-serif;fill:#b3261e}}
.name{{font:14px sans-serif;fill:#1d1d1f}}
</style>
<rect width="100%" height="100%" fill="#ffffff"/>
<text class="title" x="{m}" y="{t1}">{title}</text>
<text class="notice" x="{m}" y="{t2}">{notice}</text>
"##,
        w = width,
        h = total_h,
        m = MARGIN,
        t1 = MARGIN + 6.0,
        t2 = MARGIN + 26.0,
        title = esc(title),
        notice = esc(notice),
    );
    for (i, p) in pieces.iter().copied().enumerate() {
        let b = bounds[i];
        let ox = offsets[i];
        let map = |x: f64, y: f64| (x + ox, top + (max_y - y));
        let pos = |id| {
            p.anchor(id)
                .map(|a| map(a.position.x(), a.position.y()))
                .unwrap_or((0.0, 0.0))
        };
        // Outline
        let mut d = String::new();
        for (k, sid) in p.sew_perimeter.segment_ids.iter().enumerate() {
            let seg = p.segment(*sid).expect("integrity");
            let (sx, sy) = pos(seg.start_anchor);
            if k == 0 {
                let _ = write!(d, "M{sx:.2} {sy:.2} ");
            }
            let (ex, ey) = pos(seg.end_anchor);
            match seg.geometry {
                SegmentGeometry::Line => {
                    let _ = write!(d, "L{ex:.2} {ey:.2} ");
                }
                SegmentGeometry::CubicBezier {
                    control_1,
                    control_2,
                } => {
                    let (ax, ay) = map(control_1.x(), control_1.y());
                    let (bx, by) = map(control_2.x(), control_2.y());
                    let _ = write!(d, "C{ax:.2} {ay:.2} {bx:.2} {by:.2} {ex:.2} {ey:.2} ");
                }
            }
        }
        match cut_line(p, &ToleranceProfile::synthetic_dev()) {
            Ok(Some(cut)) => {
                let mut c = String::new();
                for (k, q) in cut.iter().enumerate() {
                    let (x, y) = map(q.x, q.y);
                    let _ = write!(c, "{}{x:.2} {y:.2} ", if k == 0 { "M" } else { "L" });
                }
                let _ = writeln!(s, r#"<path class="cut" d="{c}Z"/>"#);
                let _ = writeln!(s, r#"<path class="sew" d="{d}Z"/>"#);
            }
            _ => {
                let _ = writeln!(s, r#"<path class="outline" d="{d}Z"/>"#);
            }
        }
        for seg in p
            .segments
            .iter()
            .filter(|s| s.role != SegmentRole::Perimeter)
        {
            let is_dart = p
                .features
                .iter()
                .any(|f| f.kind == FeatureKind::Dart && f.segment_ids.contains(&seg.segment_id));
            let (x1, y1) = pos(seg.start_anchor);
            let (x2, y2) = pos(seg.end_anchor);
            let _ = writeln!(
                s,
                r#"<line class="{}" x1="{x1:.2}" y1="{y1:.2}" x2="{x2:.2}" y2="{y2:.2}"/>"#,
                if is_dart { "dart" } else { "internal" }
            );
        }
        for f in p.features.iter().filter(|f| f.kind == FeatureKind::Notch) {
            let at = match f.anchor {
                AnchorRef::Anchor { anchor_id } => Some(pos(anchor_id)),
                AnchorRef::SegmentParameter { segment_id, t } => p
                    .segment(segment_id)
                    .and_then(|seg| Curve::from_segment(p, seg).ok())
                    .and_then(|c| c.eval(t).ok())
                    .map(|q| map(q.x, q.y)),
            };
            if let Some((nx, ny)) = at {
                let _ = writeln!(
                    s,
                    r#"<circle class="notch" cx="{nx:.2}" cy="{ny:.2}" r="3"/>"#
                );
            }
        }
        // Grain with arrowheads at both ends.
        let (gx1, gy1) = map(p.grain.start.x(), p.grain.start.y());
        let (gx2, gy2) = map(p.grain.end.x(), p.grain.end.y());
        let (dx, dy) = (gx2 - gx1, gy2 - gy1);
        let n = (dx * dx + dy * dy).sqrt();
        let (ux, uy) = if n > 0.0 {
            (dx / n, dy / n)
        } else {
            (0.0, 1.0)
        };
        let (gx1, gy1, gx2, gy2) = (
            gx1 + ux * 60.0,
            gy1 + uy * 60.0,
            gx2 - ux * 60.0,
            gy2 - uy * 60.0,
        );
        let head = |x: f64, y: f64, sx: f64, sy: f64| {
            format!(
                "M{:.2} {:.2} L{x:.2} {y:.2} L{:.2} {:.2}",
                x - sx * 14.0 - sy * 6.0,
                y - sy * 14.0 + sx * 6.0,
                x - sx * 14.0 + sy * 6.0,
                y - sy * 14.0 - sx * 6.0
            )
        };
        let _ = writeln!(
            s,
            r#"<line class="grain" x1="{gx1:.2}" y1="{gy1:.2}" x2="{gx2:.2}" y2="{gy2:.2}"/><path class="grain" d="{} {}"/>"#,
            head(gx2, gy2, ux, uy),
            head(gx1, gy1, -ux, -uy)
        );
        if labels {
            for a in p
                .anchors
                .iter()
                .filter(|a| !is_generated(a.semantic_code.as_deref()))
            {
                let (ax, ay) = map(a.position.x(), a.position.y());
                let _ = writeln!(
                    s,
                    r#"<circle class="pt" cx="{ax:.2}" cy="{ay:.2}" r="1.6"/><text class="lbl" x="{:.2}" y="{:.2}">{}</text>"#,
                    ax + 3.0,
                    ay - 3.0,
                    esc(a
                        .semantic_code
                        .as_deref()
                        .unwrap_or("")
                        .trim_start_matches('p'))
                );
            }
        }
        let (cx, _) = map((b.min_x + b.max_x) / 2.0, b.min_y);
        let _ = writeln!(
            s,
            r#"<text class="name" x="{cx:.2}" y="{:.2}" text-anchor="middle">{} × {}</text>"#,
            top + height + 26.0,
            esc(&p.name),
            p.cut_quantity
        );
    }
    // 100 mm scale bar (prints true to size at 100 %).
    let sy = total_h - 16.0;
    let _ = writeln!(
        s,
        r##"<line x1="{m}" y1="{sy}" x2="{e}" y2="{sy}" stroke="#1d1d1f" stroke-width="2"/><text class="lbl" x="{t}" y="{ty}">100 mm</text>"##,
        m = MARGIN,
        e = MARGIN + 100.0,
        t = MARGIN + 106.0,
        ty = sy + 3.0
    );
    s.push_str("</svg>\n");
    s
}
