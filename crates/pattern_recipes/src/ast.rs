use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Unit {
    Length,
    Scalar,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub enum Expr {
    Number {
        value: f64,
        unit: Unit,
    },
    Name(String),
    Neg(Box<Expr>),
    Bin {
        op: BinOp,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Cmp {
    Lt,
    Le,
    Gt,
    Ge,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Policy {
    Keep,
    TranslateAdjacent,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Let {
    pub name: String,
    pub expr: Expr,
    pub unit: Unit,
    pub line: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Assert {
    pub lhs: Expr,
    pub cmp: Cmp,
    pub rhs: Expr,
    pub line: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MoveStep {
    pub step_id: String,
    pub piece_code: String,
    pub anchor_code: String,
    pub dx: Expr,
    pub dy: Expr,
    pub policy: Policy,
    pub line: usize,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Recipe {
    pub name: String,
    pub version: u32,
    pub garment: String,
    pub inputs: Vec<String>,
    pub lets: Vec<Let>,
    pub asserts: Vec<Assert>,
    pub steps: Vec<MoveStep>,
}
