//! Recursive-descent parser. As Apigee documents, `||` binds tighter than
//! `&&`, so `A && B || C && D` is `A && (B || C) && D`.

use super::ast::{Comparison, Expr, Op, Operand};
use super::lexer::Tok;
use crate::pattern::{self, PatternKind};
use gw_core::Value;

pub struct Parser {
    toks: Vec<Tok>,
    pos: usize,
}

impl Parser {
    pub fn new(toks: Vec<Tok>) -> Self {
        Parser { toks, pos: 0 }
    }

    /// Parse the whole token list as one expression.
    pub fn parse(mut self) -> Result<Expr, String> {
        if self.toks.is_empty() {
            return Err("empty condition".into());
        }
        let expr = self.and_expr()?;
        match self.peek() {
            Some(tok) => Err(format!("unexpected token {tok:?}")),
            None => Ok(expr),
        }
    }

    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }

    fn and_expr(&mut self) -> Result<Expr, String> {
        let mut left = self.or_expr()?;
        while self.peek() == Some(&Tok::And) {
            self.pos += 1;
            left = Expr::And(Box::new(left), Box::new(self.or_expr()?));
        }
        Ok(left)
    }

    fn or_expr(&mut self) -> Result<Expr, String> {
        let mut left = self.unary()?;
        while self.peek() == Some(&Tok::Or) {
            self.pos += 1;
            left = Expr::Or(Box::new(left), Box::new(self.unary()?));
        }
        Ok(left)
    }

    fn unary(&mut self) -> Result<Expr, String> {
        match self.peek() {
            Some(Tok::Not) => {
                self.pos += 1;
                Ok(Expr::Not(Box::new(self.unary()?)))
            }
            Some(Tok::LParen) => {
                self.pos += 1;
                let inner = self.and_expr()?;
                if self.peek() != Some(&Tok::RParen) {
                    return Err("missing `)`".into());
                }
                self.pos += 1;
                Ok(inner)
            }
            _ => self.comparison(),
        }
    }

    fn operand(&mut self) -> Result<Operand, String> {
        let tok = self.toks.get(self.pos).cloned();
        self.pos += 1;
        match tok {
            Some(Tok::Str(s)) => Ok(Operand::Lit(Value::Str(s))),
            Some(Tok::Lit(v)) => Ok(Operand::Lit(v)),
            Some(Tok::Var(v)) => Ok(Operand::Var(v)),
            Some(other) => Err(format!("expected a variable or literal, found {other:?}")),
            None => Err("unexpected end of condition".into()),
        }
    }

    fn comparison(&mut self) -> Result<Expr, String> {
        let left = self.operand()?;
        let Some(Tok::Op(op)) = self.peek().cloned() else {
            return Ok(Expr::Truthy(left));
        };
        self.pos += 1;
        let right = self.operand()?;
        let compiled = match (&right, pattern_kind(op)) {
            (Operand::Lit(v), Some(kind)) if !v.is_null() => {
                Some(pattern::compile(kind, &v.to_string())?)
            }
            _ => None,
        };
        Ok(Expr::Cmp(Comparison {
            left,
            op,
            right,
            compiled,
        }))
    }
}

/// The pattern kind an operator matches with, if it is a pattern operator.
pub fn pattern_kind(op: Op) -> Option<PatternKind> {
    match op {
        Op::Matches => Some(PatternKind::Glob),
        Op::JavaRegex => Some(PatternKind::JavaRegex),
        Op::MatchesPath => Some(PatternKind::Path),
        _ => None,
    }
}
