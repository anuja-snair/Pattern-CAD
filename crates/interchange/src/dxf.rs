//! Bounded ASCII DXF reader (P1-048; M1-052 "sandbox/resource checks → syntactic parse").
//!
//! Hostile input is expected: every structure has a budget, binary DXF is
//! refused, malformed pairs fail with a typed error and line number.

use crate::neutral::*;
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DxfLimits {
    pub max_bytes: usize,
    pub max_pairs: usize,
    pub max_entities: usize,
    pub max_vertices: usize,
    pub max_blocks: usize,
    pub max_text_chars: usize,
}

impl Default for DxfLimits {
    fn default() -> Self {
        Self {
            max_bytes: 32 << 20,
            max_pairs: 4_000_000,
            max_entities: 200_000,
            max_vertices: 100_000,
            max_blocks: 10_000,
            max_text_chars: 2_048,
        }
    }
}

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum DxfError {
    #[error("file exceeds the size budget")]
    TooLarge,
    #[error("binary DXF is not supported; export ASCII DXF")]
    Binary,
    #[error("line {line}: invalid group code")]
    BadGroupCode { line: usize },
    #[error("line {line}: invalid number for group code {code}")]
    BadNumber { line: usize, code: i32 },
    #[error("unexpected end of file (missing value or EOF marker)")]
    Truncated,
    #[error("budget exceeded: {0}")]
    Budget(&'static str),
    #[error("structure error: {0}")]
    Structure(String),
}

#[derive(Debug, Clone)]
struct Pair {
    code: i32,
    value: String,
    line: usize,
}

fn pairs(text: &str, limits: &DxfLimits) -> Result<Vec<Pair>, DxfError> {
    let mut out = Vec::new();
    let mut lines = text.lines().enumerate();
    while let Some((i, code_line)) = lines.next() {
        let code_s = code_line.trim();
        if code_s.is_empty() && out.is_empty() {
            continue;
        }
        let code: i32 = code_s
            .parse()
            .map_err(|_| DxfError::BadGroupCode { line: i + 1 })?;
        let (_, value) = lines.next().ok_or(DxfError::Truncated)?;
        out.push(Pair {
            code,
            value: value.trim_end_matches('\r').to_string(),
            line: i + 1,
        });
        if out.len() > limits.max_pairs {
            return Err(DxfError::Budget("group pairs"));
        }
    }
    Ok(out)
}

fn num(p: &Pair) -> Result<f64, DxfError> {
    p.value
        .trim()
        .parse::<f64>()
        .ok()
        .filter(|v| v.is_finite())
        .ok_or(DxfError::BadNumber {
            line: p.line,
            code: p.code,
        })
}

fn int(p: &Pair) -> Result<i64, DxfError> {
    p.value
        .trim()
        .parse::<i64>()
        .map_err(|_| DxfError::BadNumber {
            line: p.line,
            code: p.code,
        })
}

/// Parse ASCII DXF bytes into the neutral model.
pub fn parse(bytes: &[u8], limits: &DxfLimits) -> Result<NeutralDocument, DxfError> {
    if bytes.len() > limits.max_bytes {
        return Err(DxfError::TooLarge);
    }
    if bytes.starts_with(b"AutoCAD Binary DXF") {
        return Err(DxfError::Binary);
    }
    let mut doc = NeutralDocument::default();
    let text = match std::str::from_utf8(bytes) {
        Ok(t) => t.to_owned(),
        Err(_) => {
            // Legacy code pages: decode bytes 1:1 (Latin-1) and say so.
            doc.warnings
                .push("file is not UTF-8; text decoded as Latin-1".into());
            bytes.iter().map(|&b| char::from(b)).collect()
        }
    };
    let ps = pairs(&text, limits)?;
    let mut i = 0;
    let mut saw_eof = false;
    let mut entity_count = 0usize;
    while i < ps.len() {
        let p = &ps[i];
        if p.code != 0 {
            return Err(DxfError::Structure(format!(
                "line {}: expected group 0",
                p.line
            )));
        }
        match p.value.as_str() {
            "EOF" => {
                saw_eof = true;
                break;
            }
            "SECTION" => {
                let name = ps
                    .get(i + 1)
                    .filter(|q| q.code == 2)
                    .ok_or(DxfError::Truncated)?
                    .value
                    .clone();
                i += 2;
                let end = (i..ps.len())
                    .find(|&j| ps[j].code == 0 && ps[j].value == "ENDSEC")
                    .ok_or(DxfError::Structure(format!("section {name} not closed")))?;
                let body = &ps[i..end];
                match name.as_str() {
                    "HEADER" => doc.header = header(body)?,
                    "BLOCKS" => {
                        doc.blocks = blocks(body, limits, &mut doc.unsupported, &mut entity_count)?
                    }
                    "ENTITIES" => {
                        doc.entities =
                            entities(body, limits, &mut doc.unsupported, &mut entity_count)?
                    }
                    _ => {}
                }
                i = end + 1;
            }
            other => {
                return Err(DxfError::Structure(format!(
                    "line {}: unexpected '{}'",
                    p.line,
                    short(other)
                )))
            }
        }
    }
    if !saw_eof {
        return Err(DxfError::Truncated);
    }
    Ok(doc)
}

fn short(s: &str) -> String {
    s.chars().take(40).collect()
}

fn header(body: &[Pair]) -> Result<DxfHeader, DxfError> {
    let mut h = DxfHeader::default();
    let mut var: Option<&str> = None;
    for p in body {
        match (p.code, var) {
            (9, _) => var = Some(p.value.as_str()),
            (1, Some("$ACADVER")) => h.acad_version = Some(short(&p.value)),
            (70, Some("$INSUNITS")) => h.insunits = Some(int(p)?),
            _ => {}
        }
    }
    Ok(h)
}

fn blocks(
    body: &[Pair],
    limits: &DxfLimits,
    unsupported: &mut BTreeMap<String, usize>,
    count: &mut usize,
) -> Result<Vec<NeutralBlock>, DxfError> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < body.len() {
        if body[i].code == 0 && body[i].value == "BLOCK" {
            let start = i + 1;
            let end = (start..body.len())
                .find(|&j| body[j].code == 0 && body[j].value == "ENDBLK")
                .ok_or(DxfError::Structure("BLOCK without ENDBLK".into()))?;
            // Block header: group codes until the first entity (group 0).
            let first_entity = (start..end).find(|&j| body[j].code == 0).unwrap_or(end);
            let (mut name, mut base) = (String::new(), [0.0, 0.0]);
            for p in &body[start..first_entity] {
                match p.code {
                    2 => name = short(&p.value),
                    10 => base[0] = num(p)?,
                    20 => base[1] = num(p)?,
                    _ => {}
                }
            }
            let ents = entities(&body[first_entity..end], limits, unsupported, count)?;
            out.push(NeutralBlock {
                name,
                base,
                entities: ents,
            });
            if out.len() > limits.max_blocks {
                return Err(DxfError::Budget("blocks"));
            }
            // Skip ENDBLK and its trailing group codes.
            i = end + 1;
            while i < body.len() && body[i].code != 0 {
                i += 1;
            }
        } else {
            i += 1;
        }
    }
    Ok(out)
}

fn entities(
    body: &[Pair],
    limits: &DxfLimits,
    unsupported: &mut BTreeMap<String, usize>,
    count: &mut usize,
) -> Result<Vec<NeutralEntity>, DxfError> {
    let mut out = Vec::new();
    let mut i = 0;
    while i < body.len() {
        let p = &body[i];
        if p.code != 0 {
            i += 1;
            continue;
        }
        let kind = p.value.clone();
        let mut j = i + 1;
        while j < body.len() && body[j].code != 0 {
            j += 1;
        }
        let props = &body[i + 1..j];
        *count += 1;
        if *count > limits.max_entities {
            return Err(DxfError::Budget("entities"));
        }
        let layer = props
            .iter()
            .find(|q| q.code == 8)
            .map(|q| short(&q.value))
            .unwrap_or_else(|| "0".into());
        let get = |c: i32| props.iter().find(|q| q.code == c);
        let f = |c: i32| get(c).map(num).transpose().map(|v| v.unwrap_or(0.0));
        match kind.as_str() {
            "LINE" => out.push(NeutralEntity::Line {
                layer,
                start: [f(10)?, f(20)?],
                end: [f(11)?, f(21)?],
            }),
            "POINT" => out.push(NeutralEntity::Point {
                layer,
                at: [f(10)?, f(20)?],
            }),
            "TEXT" | "MTEXT" => {
                let mut text: String = get(1).map(|q| q.value.clone()).unwrap_or_default();
                if text.chars().count() > limits.max_text_chars {
                    text = text.chars().take(limits.max_text_chars).collect();
                }
                out.push(NeutralEntity::Text {
                    layer,
                    at: [f(10)?, f(20)?],
                    height: f(40)?,
                    text,
                });
            }
            "INSERT" => {
                let sx = get(41).map(num).transpose()?.unwrap_or(1.0);
                let sy = get(42).map(num).transpose()?.unwrap_or(1.0);
                out.push(NeutralEntity::Insert {
                    layer,
                    block: get(2).map(|q| short(&q.value)).unwrap_or_default(),
                    at: [f(10)?, f(20)?],
                    scale: [sx, sy],
                    rotation_deg: f(50)?,
                });
            }
            "LWPOLYLINE" => {
                let closed = get(70).map(int).transpose()?.unwrap_or(0) & 1 == 1;
                let (mut pts, mut bulges): (Vec<XY>, Vec<f64>) = (vec![], vec![]);
                for q in props {
                    match q.code {
                        10 => {
                            pts.push([num(q)?, 0.0]);
                            bulges.push(0.0);
                        }
                        20 => {
                            if let Some(last) = pts.last_mut() {
                                last[1] = num(q)?;
                            }
                        }
                        42 => {
                            if let Some(b) = bulges.last_mut() {
                                *b = num(q)?;
                            }
                        }
                        _ => {}
                    }
                    if pts.len() > limits.max_vertices {
                        return Err(DxfError::Budget("polyline vertices"));
                    }
                }
                out.push(NeutralEntity::Polyline {
                    layer,
                    points: pts,
                    bulges,
                    closed,
                });
            }
            "POLYLINE" => {
                let closed = get(70).map(int).transpose()?.unwrap_or(0) & 1 == 1;
                let (mut pts, mut bulges): (Vec<XY>, Vec<f64>) = (vec![], vec![]);
                // VERTEX records follow until SEQEND.
                let mut k = j;
                while k < body.len() && !(body[k].code == 0 && body[k].value == "SEQEND") {
                    if body[k].code == 0 && body[k].value == "VERTEX" {
                        let mut m = k + 1;
                        let (mut x, mut y, mut b) = (0.0, 0.0, 0.0);
                        while m < body.len() && body[m].code != 0 {
                            match body[m].code {
                                10 => x = num(&body[m])?,
                                20 => y = num(&body[m])?,
                                42 => b = num(&body[m])?,
                                _ => {}
                            }
                            m += 1;
                        }
                        pts.push([x, y]);
                        bulges.push(b);
                        if pts.len() > limits.max_vertices {
                            return Err(DxfError::Budget("polyline vertices"));
                        }
                        k = m;
                    } else {
                        k += 1;
                    }
                }
                if k >= body.len() {
                    return Err(DxfError::Structure("POLYLINE without SEQEND".into()));
                }
                out.push(NeutralEntity::Polyline {
                    layer,
                    points: pts,
                    bulges,
                    closed,
                });
                // Skip SEQEND and its properties.
                j = k + 1;
                while j < body.len() && body[j].code != 0 {
                    j += 1;
                }
            }
            "VERTEX" | "SEQEND" => {
                return Err(DxfError::Structure(format!("{kind} outside POLYLINE")))
            }
            other => *unsupported.entry(short(other)).or_insert(0) += 1,
        }
        i = j;
    }
    Ok(out)
}
