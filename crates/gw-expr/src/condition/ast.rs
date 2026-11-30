use gw_core::Value;
use regex::Regex;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Op {
    Eq,
    Ne,
    EqIgnoreCase,
    Gt,
    Ge,
    Lt,
    Le,
    Matches,
    JavaRegex,
    MatchesPath,
    StartsWith,
}

#[derive(Debug, Clone)]
pub enum Operand {
    Var(String),
    Lit(Value),
}

#[derive(Debug, Clone)]
pub enum Expr {
    And(Box<Expr>, Box<Expr>),
    Or(Box<Expr>, Box<Expr>),
    Not(Box<Expr>),
    Cmp(Comparison),
    Truthy(Operand),
}

#[derive(Debug, Clone)]
pub struct Comparison {
    pub left: Operand,
    pub op: Op,
    pub right: Operand,
    /// Compiled at parse time when the right side is a literal pattern.
    pub compiled: Option<Regex>,
}
