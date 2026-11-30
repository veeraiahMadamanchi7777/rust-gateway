//! The Apigee condition language: symbol and word operators, the
//! null-operand table, operand type adaptation and pattern matching.

mod ast;
mod compare;
mod eval;
mod lexer;
mod parser;

use gw_core::Variables;

#[derive(Debug, thiserror::Error, PartialEq)]
#[error("invalid condition `{source_text}`: {message}")]
pub struct ConditionError {
    pub source_text: String,
    pub message: String,
}

/// A parsed condition, ready to evaluate against flow variables.
#[derive(Debug, Clone)]
pub struct Condition {
    source: String,
    expr: ast::Expr,
}

impl Condition {
    pub fn parse(source: &str) -> Result<Condition, ConditionError> {
        let fail = |message: String| ConditionError {
            source_text: source.to_string(),
            message,
        };
        let toks = lexer::tokenize(source).map_err(fail)?;
        let expr = parser::Parser::new(toks).parse().map_err(fail)?;
        Ok(Condition {
            source: source.trim().to_string(),
            expr,
        })
    }

    pub fn source(&self) -> &str {
        &self.source
    }

    pub fn evaluate(&self, vars: &dyn Variables) -> bool {
        eval::eval(&self.expr, vars)
    }
}

/// Two conditions are equal when their source text is equal.
impl PartialEq for Condition {
    fn eq(&self, other: &Self) -> bool {
        self.source == other.source
    }
}
