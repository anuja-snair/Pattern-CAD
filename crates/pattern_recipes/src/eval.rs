//! Deterministic evaluation of a parsed recipe against measurement values.

use crate::ast::*;
use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq, thiserror::Error)]
pub enum EvalError {
    #[error("required input '{0}' has no value")]
    MissingInput(String),
    #[error("line {line}: division by zero")]
    DivisionByZero { line: usize },
    #[error("line {line}: result is not finite")]
    NonFinite { line: usize },
    #[error("line {line}: precondition failed")]
    AssertFailed { line: usize },
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct EvaluatedStep {
    pub step_id: String,
    pub piece_code: String,
    pub anchor_code: String,
    pub dx_mm: f64,
    pub dy_mm: f64,
    pub policy: Policy,
}

fn eval(e: &Expr, env: &BTreeMap<String, f64>, line: usize) -> Result<f64, EvalError> {
    let v = match e {
        Expr::Number { value, .. } => *value,
        Expr::Name(n) => *env.get(n).expect("names are resolved at parse time"),
        Expr::Neg(x) => -eval(x, env, line)?,
        Expr::Bin { op, lhs, rhs } => {
            let (a, b) = (eval(lhs, env, line)?, eval(rhs, env, line)?);
            match op {
                BinOp::Add => a + b,
                BinOp::Sub => a - b,
                BinOp::Mul => a * b,
                BinOp::Div => {
                    if b == 0.0 {
                        return Err(EvalError::DivisionByZero { line });
                    }
                    a / b
                }
            }
        }
    };
    if v.is_finite() {
        Ok(v)
    } else {
        Err(EvalError::NonFinite { line })
    }
}

/// Evaluate lets, check asserts and compute every step's delta (mm).
pub fn evaluate(
    recipe: &Recipe,
    inputs: &BTreeMap<String, f64>,
) -> Result<Vec<EvaluatedStep>, EvalError> {
    let mut env = BTreeMap::new();
    for code in &recipe.inputs {
        let v = *inputs
            .get(code)
            .ok_or_else(|| EvalError::MissingInput(code.clone()))?;
        if !v.is_finite() {
            return Err(EvalError::NonFinite { line: 0 });
        }
        env.insert(code.clone(), v);
    }
    for l in &recipe.lets {
        let v = eval(&l.expr, &env, l.line)?;
        env.insert(l.name.clone(), v);
    }
    for a in &recipe.asserts {
        let (x, y) = (eval(&a.lhs, &env, a.line)?, eval(&a.rhs, &env, a.line)?);
        let ok = match a.cmp {
            Cmp::Lt => x < y,
            Cmp::Le => x <= y,
            Cmp::Gt => x > y,
            Cmp::Ge => x >= y,
        };
        if !ok {
            return Err(EvalError::AssertFailed { line: a.line });
        }
    }
    recipe
        .steps
        .iter()
        .map(|s| {
            Ok(EvaluatedStep {
                step_id: s.step_id.clone(),
                piece_code: s.piece_code.clone(),
                anchor_code: s.anchor_code.clone(),
                dx_mm: eval(&s.dx, &env, s.line)?,
                dy_mm: eval(&s.dy, &env, s.line)?,
                policy: s.policy,
            })
        })
        .collect()
}
