//! Recursive-descent parser with static unit checking and resource budgets.

use crate::ast::*;
use crate::lexer::{lex, Tok, Token};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[error("recipe error at line {line}, column {col}: {message}")]
pub struct ParseError {
    pub line: usize,
    pub col: usize,
    pub message: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecipeLimits {
    pub max_source_bytes: usize,
    pub max_tokens: usize,
    pub max_depth: usize,
    pub max_statements: usize,
}

impl Default for RecipeLimits {
    fn default() -> Self {
        Self {
            max_source_bytes: 64 * 1024,
            max_tokens: 20_000,
            max_depth: 32,
            max_statements: 512,
        }
    }
}

const KEYWORDS: [&str; 11] = [
    "recipe",
    "version",
    "garment",
    "input",
    "let",
    "assert",
    "step",
    "move",
    "by",
    "keep",
    "translate_adjacent",
];

fn is_code(s: &str) -> bool {
    !s.is_empty()
        && s.as_bytes()[0].is_ascii_lowercase()
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
}

struct P<'a> {
    toks: &'a [Token],
    pos: usize,
    limits: RecipeLimits,
    scope: BTreeMap<String, Unit>,
}

impl P<'_> {
    fn peek(&self) -> &Token {
        &self.toks[self.pos.min(self.toks.len() - 1)]
    }

    fn err<T>(&self, message: impl Into<String>) -> Result<T, ParseError> {
        let t = self.peek();
        Err(ParseError {
            line: t.line,
            col: t.col,
            message: message.into(),
        })
    }

    fn next(&mut self) -> Token {
        let t = self.peek().clone();
        if self.pos < self.toks.len() {
            self.pos += 1;
        }
        t
    }

    fn ident(&mut self, what: &str) -> Result<String, ParseError> {
        match self.peek().tok.clone() {
            Tok::Ident(s) => {
                self.next();
                Ok(s)
            }
            _ => self.err(format!("expected {what}")),
        }
    }

    fn code(&mut self, what: &str) -> Result<String, ParseError> {
        let s = self.ident(what)?;
        if !is_code(&s) || KEYWORDS.contains(&s.as_str()) {
            self.pos -= 1;
            return self.err(format!("'{s}' is not a valid {what}"));
        }
        Ok(s)
    }

    fn keyword(&mut self, kw: &str) -> Result<(), ParseError> {
        match &self.peek().tok {
            Tok::Ident(s) if s == kw => {
                self.next();
                Ok(())
            }
            _ => self.err(format!("expected '{kw}'")),
        }
    }

    fn sym(&mut self, c: char) -> Result<(), ParseError> {
        if self.peek().tok == Tok::Sym(c) {
            self.next();
            Ok(())
        } else {
            self.err(format!("expected '{c}'"))
        }
    }

    fn end_of_line(&mut self) -> Result<(), ParseError> {
        if self.peek().tok == Tok::Newline {
            self.next();
            Ok(())
        } else {
            self.err("unexpected tokens at end of statement")
        }
    }

    fn skip_blank(&mut self) {
        while self.pos < self.toks.len() && self.peek().tok == Tok::Newline {
            self.pos += 1;
        }
    }

    // expr := term (('+'|'-') term)*
    fn expr(&mut self, depth: usize) -> Result<(Expr, Unit), ParseError> {
        if depth > self.limits.max_depth {
            return self.err("expression nesting budget exceeded");
        }
        let (mut lhs, mut lu) = self.term(depth + 1)?;
        while let Tok::Sym(c @ ('+' | '-')) = self.peek().tok {
            self.next();
            let (rhs, ru) = self.term(depth + 1)?;
            if lu != ru {
                return self.err("cannot add or subtract a length and a scalar");
            }
            let op = if c == '+' { BinOp::Add } else { BinOp::Sub };
            lhs = Expr::Bin {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
            lu = ru;
        }
        Ok((lhs, lu))
    }

    // term := unary (('*'|'/') unary)*
    fn term(&mut self, depth: usize) -> Result<(Expr, Unit), ParseError> {
        if depth > self.limits.max_depth {
            return self.err("expression nesting budget exceeded");
        }
        let (mut lhs, mut lu) = self.unary(depth + 1)?;
        while let Tok::Sym(c @ ('*' | '/')) = self.peek().tok {
            self.next();
            let (rhs, ru) = self.unary(depth + 1)?;
            let unit = match (c, lu, ru) {
                ('*', Unit::Length, Unit::Length) => {
                    return self.err("length × length is not allowed")
                }
                ('*', Unit::Length, _) | ('*', _, Unit::Length) => Unit::Length,
                ('*', _, _) => Unit::Scalar,
                ('/', Unit::Length, Unit::Length) => Unit::Scalar,
                ('/', Unit::Length, Unit::Scalar) => Unit::Length,
                ('/', Unit::Scalar, Unit::Length) => {
                    return self.err("scalar ÷ length is not allowed")
                }
                _ => Unit::Scalar,
            };
            let op = if c == '*' { BinOp::Mul } else { BinOp::Div };
            lhs = Expr::Bin {
                op,
                lhs: Box::new(lhs),
                rhs: Box::new(rhs),
            };
            lu = unit;
        }
        Ok((lhs, lu))
    }

    fn unary(&mut self, depth: usize) -> Result<(Expr, Unit), ParseError> {
        if depth > self.limits.max_depth {
            return self.err("expression nesting budget exceeded");
        }
        match self.peek().tok.clone() {
            Tok::Sym('-') => {
                self.next();
                let (e, u) = self.unary(depth + 1)?;
                Ok((Expr::Neg(Box::new(e)), u))
            }
            Tok::Sym('(') => {
                self.next();
                let r = self.expr(depth + 1)?;
                self.sym(')')?;
                Ok(r)
            }
            Tok::Number { value, mm } => {
                self.next();
                let unit = if mm { Unit::Length } else { Unit::Scalar };
                Ok((Expr::Number { value, unit }, unit))
            }
            Tok::Ident(name) => {
                let Some(unit) = self.scope.get(&name).copied() else {
                    return self.err(format!("'{name}' is not a declared input or earlier let"));
                };
                self.next();
                Ok((Expr::Name(name), unit))
            }
            _ => self.err("expected a number, name or '('"),
        }
    }

    fn declare(&mut self, name: &str, unit: Unit) -> Result<(), ParseError> {
        if self.scope.insert(name.to_owned(), unit).is_some() {
            self.pos -= 1;
            return self.err(format!("'{name}' is already defined"));
        }
        Ok(())
    }
}

/// Parse and statically check a recipe.
pub fn parse_recipe(src: &str, limits: &RecipeLimits) -> Result<Recipe, ParseError> {
    if src.len() > limits.max_source_bytes {
        return Err(ParseError {
            line: 0,
            col: 0,
            message: "recipe exceeds the size budget".into(),
        });
    }
    let toks = lex(src, limits.max_tokens).map_err(|(line, col, message)| ParseError {
        line,
        col,
        message,
    })?;
    let mut toks = toks;
    toks.push(Token {
        tok: Tok::Newline,
        line: usize::MAX,
        col: 0,
    });
    let mut p = P {
        toks: &toks,
        pos: 0,
        limits: *limits,
        scope: BTreeMap::new(),
    };

    p.skip_blank();
    p.keyword("recipe")?;
    let name = p.code("recipe name")?;
    p.keyword("version")?;
    let version = match p.next().tok {
        Tok::Number { value, mm: false } if value.fract() == 0.0 && value >= 1.0 => value as u32,
        _ => {
            p.pos -= 1;
            return p.err("version must be a positive integer");
        }
    };
    p.end_of_line()?;
    p.skip_blank();
    p.keyword("garment")?;
    let garment = p.code("garment family")?;
    p.end_of_line()?;

    let mut recipe = Recipe {
        name,
        version,
        garment,
        inputs: vec![],
        lets: vec![],
        asserts: vec![],
        steps: vec![],
    };
    let mut step_ids = BTreeSet::new();
    let mut targets = BTreeSet::new();
    let mut statements = 0usize;
    loop {
        p.skip_blank();
        if p.pos >= toks.len() - 1 {
            break;
        }
        statements += 1;
        if statements > limits.max_statements {
            return p.err("statement budget exceeded");
        }
        let line = p.peek().line;
        let kw = p.ident("a statement keyword")?;
        match kw.as_str() {
            "input" => {
                let code = p.code("measurement code")?;
                p.declare(&code, Unit::Length)?;
                recipe.inputs.push(code);
            }
            "let" => {
                let name = p.code("name")?;
                p.sym('=')?;
                let (expr, unit) = p.expr(0)?;
                if p.scope.contains_key(&name) {
                    return p.err(format!("'{name}' is already defined"));
                }
                p.scope.insert(name.clone(), unit);
                recipe.lets.push(Let {
                    name,
                    expr,
                    unit,
                    line,
                });
            }
            "assert" => {
                let (lhs, lu) = p.expr(0)?;
                let cmp = match p.next().tok {
                    Tok::Cmp("<") => Cmp::Lt,
                    Tok::Cmp("<=") => Cmp::Le,
                    Tok::Cmp(">") => Cmp::Gt,
                    Tok::Cmp(">=") => Cmp::Ge,
                    _ => {
                        p.pos -= 1;
                        return p.err("expected a comparison (<, <=, >, >=)");
                    }
                };
                let (rhs, ru) = p.expr(0)?;
                if lu != ru {
                    return p.err("assert compares a length with a scalar");
                }
                recipe.asserts.push(Assert {
                    lhs,
                    cmp,
                    rhs,
                    line,
                });
            }
            "step" => {
                let step_id = p.code("step id")?;
                if !step_ids.insert(step_id.clone()) {
                    p.pos -= 1;
                    return p.err(format!("duplicate step id '{step_id}'"));
                }
                p.sym(':')?;
                p.keyword("move")?;
                let piece_code = p.code("piece code")?;
                p.sym('.')?;
                let anchor_code = p.code("anchor code")?;
                p.keyword("by")?;
                p.sym('(')?;
                let (dx, ux) = p.expr(0)?;
                p.sym(',')?;
                let (dy, uy) = p.expr(0)?;
                p.sym(')')?;
                if ux != Unit::Length || uy != Unit::Length {
                    return p.err("move deltas must be lengths (use mm)");
                }
                let policy = match &p.peek().tok {
                    Tok::Ident(s) if s == "keep" => {
                        p.next();
                        Policy::Keep
                    }
                    Tok::Ident(s) if s == "translate_adjacent" => {
                        p.next();
                        Policy::TranslateAdjacent
                    }
                    _ => Policy::Keep,
                };
                if !targets.insert((piece_code.clone(), anchor_code.clone())) {
                    return p.err("an anchor may be moved by at most one step per recipe");
                }
                recipe.steps.push(MoveStep {
                    step_id,
                    piece_code,
                    anchor_code,
                    dx,
                    dy,
                    policy,
                    line,
                });
            }
            other => {
                p.pos -= 1;
                return p.err(format!(
                    "unknown statement '{other}' (allowed: input, let, assert, step)"
                ));
            }
        }
        p.end_of_line()?;
    }
    if recipe.steps.is_empty() {
        return Err(ParseError {
            line: 0,
            col: 0,
            message: "recipe has no steps".into(),
        });
    }
    Ok(recipe)
}
