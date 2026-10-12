//! Draft language: lexer and parser (line-oriented, bounded).
//!
//! The language is deliberately small. It has no loops, no I/O, no clock, no
//! randomness and no user-defined functions; every name is assigned exactly
//! once and may only reference names defined on earlier lines, so a draft is
//! acyclic by construction. See `docs/drafting/DRAFT_LANGUAGE.md`.

use crate::DraftError;

/// Hostile-input budgets.
pub const MAX_SOURCE_BYTES: usize = 256 * 1024;
pub const MAX_LINES: usize = 4_000;
pub const MAX_LINE_BYTES: usize = 400;
pub const MAX_EXPR_DEPTH: usize = 32;

#[derive(Debug, Clone, PartialEq)]
pub enum Tok {
    Ident(String),
    Num(f64),
    Str(String),
    Sym(char),
    DotDot,
}

fn lex(line: usize, s: &str) -> Result<Vec<Tok>, DraftError> {
    let err = |m: String| DraftError::Syntax { line, message: m };
    let b = s.as_bytes();
    let mut i = 0;
    let mut out = Vec::new();
    while i < b.len() {
        let c = b[i] as char;
        if c == '#' {
            break;
        }
        if c == ' ' || c == '\t' || c == '\r' {
            i += 1;
            continue;
        }
        if c.is_ascii_lowercase() || c == '_' {
            let st = i;
            while i < b.len() && ((b[i] as char).is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            out.push(Tok::Ident(s[st..i].to_string()));
            continue;
        }
        if c.is_ascii_uppercase() {
            return Err(err("names are lower-case (a-z, 0-9, _)".into()));
        }
        if c.is_ascii_digit() {
            let st = i;
            while i < b.len() && (b[i] as char).is_ascii_digit() {
                i += 1;
            }
            if i + 1 < b.len() && b[i] == b'.' && (b[i + 1] as char).is_ascii_digit() {
                i += 1;
                while i < b.len() && (b[i] as char).is_ascii_digit() {
                    i += 1;
                }
            }
            let v: f64 = s[st..i]
                .parse()
                .map_err(|_| err(format!("bad number '{}'", &s[st..i])))?;
            out.push(Tok::Num(v));
            continue;
        }
        if c == '.' && i + 1 < b.len() && b[i + 1] == b'.' {
            out.push(Tok::DotDot);
            i += 2;
            continue;
        }
        if c == '"' {
            let st = i + 1;
            i += 1;
            while i < b.len() && b[i] != b'"' {
                i += 1;
            }
            if i >= b.len() {
                return Err(err("unterminated string".into()));
            }
            let text = &s[st..i];
            if text.chars().any(char::is_control) {
                return Err(err("control characters are not allowed in strings".into()));
            }
            out.push(Tok::Str(text.to_string()));
            i += 1;
            continue;
        }
        if "()+-*/=,".contains(c) {
            out.push(Tok::Sym(c));
            i += 1;
            continue;
        }
        return Err(err(format!("unexpected character '{c}'")));
    }
    Ok(out)
}

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    /// Literal; `length` is true when a unit (mm/cm) was given. Value in mm.
    Num {
        value: f64,
        length: bool,
    },
    Name(String),
    Neg(Box<Expr>),
    Bin(char, Box<Expr>, Box<Expr>),
    Dist(String, String),
    Min(Box<Expr>, Box<Expr>),
    Max(Box<Expr>, Box<Expr>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Construction {
    Origin,
    Offset(String, Axis, Expr),
    Along(String, String, Expr),
    Extend(String, String, Expr),
    Midpoint(String, String),
    Bisector(String, String, String, Expr),
    Intersect(String, String, String, String),
    Xy(String, String),
    CircleLine(String, Expr, String, String),
    /// From P, perpendicular to line A→B, on its left (counter-clockwise), by d.
    Normal(String, String, String, Expr),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Dir {
    Axis(Axis),
    Along(String, String),
    Toward(String),
}

#[derive(Debug, Clone, PartialEq)]
pub enum Edge {
    Line(String, String),
    Curve {
        points: Vec<String>,
        start: Option<Dir>,
        end: Option<Dir>,
    },
}

impl Edge {
    pub fn first(&self) -> &str {
        match self {
            Edge::Line(a, _) => a,
            Edge::Curve { points, .. } => &points[0],
        }
    }
    pub fn last(&self) -> &str {
        match self {
            Edge::Line(_, b) => b,
            Edge::Curve { points, .. } => &points[points.len() - 1],
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mirror {
    None,
    Pair,
    OnFold,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GrainPolicy {
    Fixed,
    Allow180,
}

/// How a seam allowance relates to the drafted outline.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AllowanceKind {
    /// The drafted line is the cutting line; the sewing line lies `width` inside.
    Included,
    /// The drafted line is the sewing line; `width` is added outside for cutting.
    Added,
}

#[derive(Debug, Clone, PartialEq)]
pub struct AllowanceDef {
    pub line: usize,
    pub from: String,
    pub to: String,
    pub width: Expr,
    pub kind: AllowanceKind,
    /// Filled in by evaluation (mm).
    pub width_mm: Option<f64>,
}

/// Dart centre line from `from` (on or near the edge) to `tip`; width optional.
#[derive(Debug, Clone, PartialEq)]
pub struct DartDef {
    pub line: usize,
    pub code: String,
    pub from: String,
    pub tip: String,
    pub width: Option<Expr>,
    /// Filled in by evaluation (mm).
    pub width_mm: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct MarkDef {
    pub line: usize,
    pub code: String,
    pub at: String,
    pub forward: bool,
    pub distance: Expr,
    /// Filled in by evaluation (mm).
    pub distance_mm: Option<f64>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct PieceDef {
    pub line: usize,
    pub code: String,
    pub name: String,
    pub quantity: u16,
    pub mirror: Mirror,
    pub outline: Vec<(usize, Edge)>,
    pub internals: Vec<(String, String, String)>,
    pub darts: Vec<DartDef>,
    pub notches: Vec<(String, String)>,
    pub allowances: Vec<AllowanceDef>,
    pub marks: Vec<MarkDef>,
    pub grain: Option<(String, String, GrainPolicy)>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    Input {
        name: String,
        range: Option<(Expr, Expr)>,
    },
    Param {
        name: String,
        range: (Expr, Expr),
    },
    Let(String, Expr),
    Point(String, Construction),
    Piece(PieceDef),
    Measure {
        code: String,
        piece: String,
        from: String,
        to: String,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub struct Draft {
    pub name: String,
    pub version: u32,
    pub garment: String,
    pub status: String,
    pub sources: Vec<String>,
    pub stmts: Vec<(usize, Stmt)>,
}

struct Cur<'a> {
    line: usize,
    toks: &'a [Tok],
    i: usize,
    depth: usize,
}

const RESERVED: &[&str] = &[
    "mm",
    "cm",
    "origin",
    "up",
    "down",
    "left",
    "right",
    "along",
    "extend",
    "midpoint",
    "bisector",
    "intersect",
    "xy",
    "circle_line",
    "normal",
    "dist",
    "min",
    "max",
    "toward",
    "start",
    "end",
    "range",
];

impl<'a> Cur<'a> {
    fn err(&self, m: impl Into<String>) -> DraftError {
        DraftError::Syntax {
            line: self.line,
            message: m.into(),
        }
    }
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.i)
    }
    fn next(&mut self) -> Option<Tok> {
        let t = self.toks.get(self.i).cloned();
        self.i += 1;
        t
    }
    fn done(&self) -> bool {
        self.i >= self.toks.len()
    }
    fn expect_end(&self) -> Result<(), DraftError> {
        if self.done() {
            Ok(())
        } else {
            Err(self.err(format!("unexpected {:?}", self.toks[self.i])))
        }
    }
    fn kw(&mut self, k: &str) -> Result<(), DraftError> {
        match self.next() {
            Some(Tok::Ident(s)) if s == k => Ok(()),
            other => Err(self.err(format!("expected '{k}', found {other:?}"))),
        }
    }
    fn is_kw(&self, k: &str) -> bool {
        matches!(self.peek(), Some(Tok::Ident(s)) if s == k)
    }
    fn sym(&mut self, c: char) -> Result<(), DraftError> {
        match self.next() {
            Some(Tok::Sym(s)) if s == c => Ok(()),
            other => Err(self.err(format!("expected '{c}', found {other:?}"))),
        }
    }
    fn name(&mut self) -> Result<String, DraftError> {
        match self.next() {
            Some(Tok::Ident(s)) => {
                if RESERVED.contains(&s.as_str()) {
                    return Err(self.err(format!("'{s}' is a reserved word")));
                }
                if s.len() > 64 || !s.starts_with(|c: char| c.is_ascii_lowercase()) {
                    return Err(self.err(format!("name '{s}' must match ^[a-z][a-z0-9_]{{0,63}}$")));
                }
                Ok(s)
            }
            other => Err(self.err(format!("expected a name, found {other:?}"))),
        }
    }
    fn string(&mut self) -> Result<String, DraftError> {
        match self.next() {
            Some(Tok::Str(s)) => Ok(s),
            other => Err(self.err(format!("expected a quoted string, found {other:?}"))),
        }
    }
    fn uint(&mut self) -> Result<u32, DraftError> {
        match self.next() {
            Some(Tok::Num(v)) if (1.0..=65_535.0).contains(&v) && v.fract() == 0.0 => Ok(v as u32),
            other => Err(self.err(format!("expected a whole number 1..65535, found {other:?}"))),
        }
    }

    fn expr(&mut self) -> Result<Expr, DraftError> {
        self.depth += 1;
        if self.depth > MAX_EXPR_DEPTH {
            return Err(self.err("expression nesting too deep"));
        }
        let mut lhs = self.term()?;
        while let Some(Tok::Sym(c @ ('+' | '-'))) = self.peek().cloned() {
            self.i += 1;
            let rhs = self.term()?;
            lhs = Expr::Bin(c, Box::new(lhs), Box::new(rhs));
        }
        self.depth -= 1;
        Ok(lhs)
    }
    fn term(&mut self) -> Result<Expr, DraftError> {
        let mut lhs = self.unary()?;
        while let Some(Tok::Sym(c @ ('*' | '/'))) = self.peek().cloned() {
            self.i += 1;
            let rhs = self.unary()?;
            lhs = Expr::Bin(c, Box::new(lhs), Box::new(rhs));
        }
        Ok(lhs)
    }
    fn unary(&mut self) -> Result<Expr, DraftError> {
        if let Some(Tok::Sym('-')) = self.peek() {
            self.i += 1;
            self.depth += 1;
            if self.depth > MAX_EXPR_DEPTH {
                return Err(self.err("expression nesting too deep"));
            }
            let e = self.unary()?;
            self.depth -= 1;
            return Ok(Expr::Neg(Box::new(e)));
        }
        self.primary()
    }
    fn primary(&mut self) -> Result<Expr, DraftError> {
        match self.next() {
            Some(Tok::Num(v)) => {
                let scale = match self.peek() {
                    Some(Tok::Ident(u)) if u == "mm" => Some(1.0),
                    Some(Tok::Ident(u)) if u == "cm" => Some(10.0),
                    _ => None,
                };
                match scale {
                    Some(k) => {
                        self.i += 1;
                        Ok(Expr::Num {
                            value: v * k,
                            length: true,
                        })
                    }
                    None => Ok(Expr::Num {
                        value: v,
                        length: false,
                    }),
                }
            }
            Some(Tok::Sym('(')) => {
                let e = self.expr()?;
                self.sym(')')?;
                Ok(e)
            }
            Some(Tok::Ident(f)) if f == "dist" => {
                self.sym('(')?;
                let a = self.name()?;
                self.sym(',')?;
                let b = self.name()?;
                self.sym(')')?;
                Ok(Expr::Dist(a, b))
            }
            Some(Tok::Ident(f)) if f == "min" || f == "max" => {
                self.sym('(')?;
                let a = self.expr()?;
                self.sym(',')?;
                let b = self.expr()?;
                self.sym(')')?;
                Ok(if f == "min" {
                    Expr::Min(Box::new(a), Box::new(b))
                } else {
                    Expr::Max(Box::new(a), Box::new(b))
                })
            }
            Some(Tok::Ident(_)) => {
                self.i -= 1;
                Ok(Expr::Name(self.name()?))
            }
            other => Err(self.err(format!("expected a value, found {other:?}"))),
        }
    }
    fn range(&mut self) -> Result<(Expr, Expr), DraftError> {
        let lo = self.expr()?;
        match self.next() {
            Some(Tok::DotDot) => {}
            other => return Err(self.err(format!("expected '..', found {other:?}"))),
        }
        let hi = self.expr()?;
        Ok((lo, hi))
    }
    fn axis(&mut self) -> Option<Axis> {
        let a = match self.peek() {
            Some(Tok::Ident(s)) if s == "up" => Axis::Up,
            Some(Tok::Ident(s)) if s == "down" => Axis::Down,
            Some(Tok::Ident(s)) if s == "left" => Axis::Left,
            Some(Tok::Ident(s)) if s == "right" => Axis::Right,
            _ => return None,
        };
        self.i += 1;
        Some(a)
    }
    fn construction(&mut self) -> Result<Construction, DraftError> {
        let head = match self.peek() {
            Some(Tok::Ident(s)) => s.clone(),
            other => return Err(self.err(format!("expected a construction, found {other:?}"))),
        };
        let c = match head.as_str() {
            "origin" => {
                self.i += 1;
                Construction::Origin
            }
            "along" | "extend" => {
                self.i += 1;
                let a = self.name()?;
                let b = self.name()?;
                let d = self.expr()?;
                if head == "along" {
                    Construction::Along(a, b, d)
                } else {
                    Construction::Extend(a, b, d)
                }
            }
            "midpoint" => {
                self.i += 1;
                Construction::Midpoint(self.name()?, self.name()?)
            }
            "bisector" => {
                self.i += 1;
                let a = self.name()?;
                let v = self.name()?;
                let b = self.name()?;
                Construction::Bisector(a, v, b, self.expr()?)
            }
            "intersect" => {
                self.i += 1;
                Construction::Intersect(self.name()?, self.name()?, self.name()?, self.name()?)
            }
            "normal" => {
                self.i += 1;
                let a = self.name()?;
                let b = self.name()?;
                let p = self.name()?;
                Construction::Normal(a, b, p, self.expr()?)
            }
            "xy" => {
                self.i += 1;
                Construction::Xy(self.name()?, self.name()?)
            }
            "circle_line" => {
                self.i += 1;
                let c = self.name()?;
                let r = self.expr()?;
                Construction::CircleLine(c, r, self.name()?, self.name()?)
            }
            _ => {
                let p = self.name()?;
                let ax = self
                    .axis()
                    .ok_or_else(|| self.err("expected up/down/left/right after the point"))?;
                Construction::Offset(p, ax, self.expr()?)
            }
        };
        Ok(c)
    }
    fn dir(&mut self) -> Result<Dir, DraftError> {
        if let Some(a) = self.axis() {
            return Ok(Dir::Axis(a));
        }
        if self.is_kw("along") {
            self.i += 1;
            return Ok(Dir::Along(self.name()?, self.name()?));
        }
        if self.is_kw("toward") {
            self.i += 1;
            return Ok(Dir::Toward(self.name()?));
        }
        Err(self.err("expected a direction: up/down/left/right, 'along A B' or 'toward A'"))
    }
}

pub fn parse(src: &str) -> Result<Draft, DraftError> {
    if src.len() > MAX_SOURCE_BYTES {
        return Err(DraftError::Budget("draft source too large".into()));
    }
    let lines: Vec<&str> = src.lines().collect();
    if lines.len() > MAX_LINES {
        return Err(DraftError::Budget("too many lines".into()));
    }
    let mut header: Option<(String, u32)> = None;
    let mut garment = None;
    let mut status = None;
    let mut sources = Vec::new();
    let mut stmts = Vec::new();
    let mut piece: Option<PieceDef> = None;

    for (idx, raw) in lines.iter().enumerate() {
        let line = idx + 1;
        if raw.len() > MAX_LINE_BYTES {
            return Err(DraftError::Budget(format!("line {line} is too long")));
        }
        let toks = lex(line, raw)?;
        if toks.is_empty() {
            continue;
        }
        let mut c = Cur {
            line,
            toks: &toks,
            i: 0,
            depth: 0,
        };
        let head = match c.next() {
            Some(Tok::Ident(s)) => s,
            other => return Err(c.err(format!("expected a keyword, found {other:?}"))),
        };
        if header.is_none() && head != "draft" {
            return Err(c.err("the first statement must be 'draft <name> version <n>'"));
        }
        if let Some(p) = piece.as_mut() {
            match head.as_str() {
                "line" => {
                    let a = c.name()?;
                    let b = c.name()?;
                    p.outline.push((line, Edge::Line(a, b)));
                }
                "curve" => {
                    let mut points = vec![c.name()?, c.name()?];
                    while matches!(c.peek(), Some(Tok::Ident(s)) if s != "start" && s != "end") {
                        points.push(c.name()?);
                    }
                    let mut start = None;
                    let mut end = None;
                    if c.is_kw("start") {
                        c.i += 1;
                        start = Some(c.dir()?);
                    }
                    if c.is_kw("end") {
                        c.i += 1;
                        end = Some(c.dir()?);
                    }
                    p.outline.push((line, Edge::Curve { points, start, end }));
                }
                "internal" => p.internals.push((c.name()?, c.name()?, c.name()?)),
                "dart" => {
                    let code = c.name()?;
                    let from = c.name()?;
                    let tip = c.name()?;
                    let width = if c.is_kw("width") {
                        c.i += 1;
                        Some(c.expr()?)
                    } else {
                        None
                    };
                    p.darts.push(DartDef {
                        line,
                        code,
                        from,
                        tip,
                        width,
                        width_mm: None,
                    });
                }
                "notch" => p.notches.push((c.name()?, c.name()?)),
                "allowance" => {
                    let from = c.name()?;
                    let to = c.name()?;
                    let width = c.expr()?;
                    let kind = match c.next() {
                        Some(Tok::Ident(s)) if s == "included" => AllowanceKind::Included,
                        Some(Tok::Ident(s)) if s == "added" => AllowanceKind::Added,
                        other => {
                            return Err(c.err(format!(
                                "allowance needs 'included' (drafted line is the cutting line) or 'added' (drafted line is the sewing line), found {other:?}"
                            )))
                        }
                    };
                    p.allowances.push(AllowanceDef {
                        line,
                        from,
                        to,
                        width,
                        kind,
                        width_mm: None,
                    });
                }
                "mark" => {
                    let code = c.name()?;
                    let at = c.name()?;
                    let forward = match c.next() {
                        Some(Tok::Ident(s)) if s == "forward" => true,
                        Some(Tok::Ident(s)) if s == "back" => false,
                        other => {
                            return Err(
                                c.err(format!("expected 'forward' or 'back', found {other:?}"))
                            )
                        }
                    };
                    let distance = c.expr()?;
                    p.marks.push(MarkDef {
                        line,
                        code,
                        at,
                        forward,
                        distance,
                        distance_mm: None,
                    });
                }
                "grain" => {
                    if p.grain.is_some() {
                        return Err(c.err("a piece has exactly one grain line"));
                    }
                    let a = c.name()?;
                    let b = c.name()?;
                    let pol = match c.next() {
                        Some(Tok::Ident(s)) if s == "fixed" => GrainPolicy::Fixed,
                        Some(Tok::Ident(s)) if s == "allow_180" => GrainPolicy::Allow180,
                        other => {
                            return Err(c.err(format!(
                                "grain needs an explicit policy 'fixed' or 'allow_180', found {other:?}"
                            )))
                        }
                    };
                    p.grain = Some((a, b, pol));
                }
                "end" => {
                    c.expect_end()?;
                    let done = piece.take().expect("open piece");
                    stmts.push((done.line, Stmt::Piece(done)));
                    continue;
                }
                other => return Err(c.err(format!("'{other}' is not allowed inside a piece"))),
            }
            c.expect_end()?;
            continue;
        }
        match head.as_str() {
            "draft" => {
                if header.is_some() {
                    return Err(c.err("duplicate 'draft' header"));
                }
                let n = c.name()?;
                c.kw("version")?;
                header = Some((n, c.uint()?));
            }
            "garment" => {
                if garment.is_some() {
                    return Err(c.err("duplicate 'garment'"));
                }
                garment = Some(c.name()?);
            }
            "status" => {
                if status.is_some() {
                    return Err(c.err("duplicate 'status'"));
                }
                status = Some(c.name()?);
            }
            "source" => {
                let s = c.string()?;
                if s.trim().is_empty() || s.len() > 300 {
                    return Err(c.err("source must be 1..=300 characters"));
                }
                sources.push(s);
            }
            "input" => {
                let name = c.name()?;
                let range = if c.is_kw("range") {
                    c.i += 1;
                    Some(c.range()?)
                } else {
                    None
                };
                stmts.push((line, Stmt::Input { name, range }));
            }
            "param" => {
                let name = c.name()?;
                c.kw("range")?;
                let range = c.range()?;
                stmts.push((line, Stmt::Param { name, range }));
            }
            "let" => {
                let name = c.name()?;
                c.sym('=')?;
                stmts.push((line, Stmt::Let(name, c.expr()?)));
            }
            "point" => {
                let name = c.name()?;
                c.sym('=')?;
                stmts.push((line, Stmt::Point(name, c.construction()?)));
            }
            "piece" => {
                let code = c.name()?;
                let name = c.string()?;
                c.kw("quantity")?;
                let q = c.uint()?;
                c.kw("mirror")?;
                let mirror = match c.next() {
                    Some(Tok::Ident(s)) if s == "none" => Mirror::None,
                    Some(Tok::Ident(s)) if s == "pair" => Mirror::Pair,
                    Some(Tok::Ident(s)) if s == "on_fold" => Mirror::OnFold,
                    other => {
                        return Err(c.err(format!("expected none/pair/on_fold, found {other:?}")))
                    }
                };
                piece = Some(PieceDef {
                    line,
                    code,
                    name,
                    quantity: q as u16,
                    mirror,
                    outline: vec![],
                    internals: vec![],
                    darts: vec![],
                    notches: vec![],
                    allowances: vec![],
                    marks: vec![],
                    grain: None,
                });
            }
            "measure" => {
                let code = c.name()?;
                let piece = c.name()?;
                let from = c.name()?;
                let to = c.name()?;
                stmts.push((
                    line,
                    Stmt::Measure {
                        code,
                        piece,
                        from,
                        to,
                    },
                ));
            }
            other => return Err(c.err(format!("unknown statement '{other}'"))),
        }
        c.expect_end()?;
    }
    if piece.is_some() {
        return Err(DraftError::Syntax {
            line: lines.len(),
            message: "piece is missing its 'end'".into(),
        });
    }
    let (name, version) = header.ok_or(DraftError::Syntax {
        line: 1,
        message: "missing 'draft' header".into(),
    })?;
    Ok(Draft {
        name,
        version,
        garment: garment.ok_or(DraftError::Syntax {
            line: 1,
            message: "missing 'garment'".into(),
        })?,
        status: status.ok_or(DraftError::Syntax {
            line: 1,
            message: "missing 'status'".into(),
        })?,
        sources,
        stmts,
    })
}
