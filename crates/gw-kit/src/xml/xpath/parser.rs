//! Parses XPath 1.0 expressions: operators here, location paths in
//! `parser_path`.

use super::ast::{BinOp, Expr};
use super::functions;
use super::lexer::{tokens, Token};

pub struct Parser<'a> {
    pub(super) tokens: Vec<Token>,
    pub(super) at: usize,
    /// Declared namespaces as `(prefix, uri)`.
    pub(super) namespaces: &'a [(String, String)],
}

/// The number of binary operator levels, loosest (`or`) first.
const LEVELS: usize = 6;

pub fn parse(source: &str, namespaces: &[(String, String)]) -> Result<Expr, String> {
    let mut parser = Parser {
        tokens: tokens(source)?,
        at: 0,
        namespaces,
    };
    if parser.tokens.is_empty() {
        return Err("the expression is empty".to_string());
    }
    let expr = parser.expr()?;
    match parser.peek() {
        None => Ok(expr),
        Some(token) => Err(format!("unexpected {token:?}")),
    }
}

fn operator(level: usize, token: &Token) -> Option<BinOp> {
    let word = match token {
        Token::Name(name) => name.as_str(),
        _ => "",
    };
    Some(match (level, token, word) {
        (0, _, "or") => BinOp::Or,
        (1, _, "and") => BinOp::And,
        (2, Token::Eq, _) => BinOp::Eq,
        (2, Token::Ne, _) => BinOp::Ne,
        (3, Token::Lt, _) => BinOp::Lt,
        (3, Token::Le, _) => BinOp::Le,
        (3, Token::Gt, _) => BinOp::Gt,
        (3, Token::Ge, _) => BinOp::Ge,
        (4, Token::Plus, _) => BinOp::Add,
        (4, Token::Minus, _) => BinOp::Sub,
        (5, Token::Star, _) => BinOp::Mul,
        (5, _, "div") => BinOp::Div,
        (5, _, "mod") => BinOp::Mod,
        _ => return None,
    })
}

impl Parser<'_> {
    pub(super) fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.at)
    }

    pub(super) fn peek_at(&self, ahead: usize) -> Option<&Token> {
        self.tokens.get(self.at + ahead)
    }

    pub(super) fn eat(&mut self, token: &Token) -> bool {
        let found = self.peek() == Some(token);
        if found {
            self.at += 1;
        }
        found
    }

    pub(super) fn expect(&mut self, token: &Token) -> Result<(), String> {
        match self.eat(token) {
            true => Ok(()),
            false => Err(format!("expected {token:?}, found {:?}", self.peek())),
        }
    }

    pub(super) fn expr(&mut self) -> Result<Expr, String> {
        self.binary(0)
    }

    fn binary(&mut self, level: usize) -> Result<Expr, String> {
        if level == LEVELS {
            return self.unary();
        }
        let mut left = self.binary(level + 1)?;
        while let Some(op) = self.peek().and_then(|token| operator(level, token)) {
            self.at += 1;
            let right = self.binary(level + 1)?;
            left = Expr::Binary(op, Box::new(left), Box::new(right));
        }
        Ok(left)
    }

    fn unary(&mut self) -> Result<Expr, String> {
        if self.eat(&Token::Minus) {
            return Ok(Expr::Negate(Box::new(self.unary()?)));
        }
        let mut left = self.path()?;
        while self.eat(&Token::Pipe) {
            left = Expr::Union(Box::new(left), Box::new(self.path()?));
        }
        Ok(left)
    }

    /// A parenthesised expression, a literal, a number or a function call.
    pub(super) fn primary(&mut self) -> Result<Expr, String> {
        let token = self.peek().cloned();
        self.at += 1;
        match token {
            Some(Token::LParen) => {
                let inner = self.expr()?;
                self.expect(&Token::RParen)?;
                Ok(inner)
            }
            Some(Token::Literal(text)) => Ok(Expr::Literal(text)),
            Some(Token::Number(value)) => Ok(Expr::Number(value)),
            Some(Token::Name(name)) => self.call(name),
            Some(Token::Dollar) => match self.peek().cloned() {
                Some(Token::Name(name)) => {
                    self.at += 1;
                    Ok(Expr::Variable(name))
                }
                _ => Err("`$` must be followed by a variable name".to_string()),
            },
            other => Err(format!("unexpected {other:?}")),
        }
    }

    fn call(&mut self, name: String) -> Result<Expr, String> {
        self.expect(&Token::LParen)?;
        let mut args = Vec::new();
        while !self.eat(&Token::RParen) {
            if !args.is_empty() {
                self.expect(&Token::Comma)?;
            }
            args.push(self.expr()?);
        }
        functions::check(&name, args.len())?;
        Ok(Expr::Call(name, args))
    }
}
