//! Parses location paths: `/a/b[1]/@c`, `//a`, `(expr)[2]/b`.

use super::ast::{Axis, Expr, NodeTest, Path, Start, Step};
use super::lexer::Token;
use super::parser::Parser;

const NODE_TYPES: [&str; 4] = ["text", "node", "comment", "processing-instruction"];

/// `//` stands for `/descendant-or-self::node()/`.
fn anywhere() -> Step {
    Step {
        axis: Axis::DescendantOrSelf,
        test: NodeTest::AnyNode,
        predicates: Vec::new(),
    }
}

fn axis(name: &str) -> Result<Axis, String> {
    Ok(match name {
        "child" => Axis::Child,
        "descendant" => Axis::Descendant,
        "descendant-or-self" => Axis::DescendantOrSelf,
        "self" => Axis::SelfNode,
        "attribute" => Axis::Attribute,
        other => return Err(format!("the `{other}` axis is not supported")),
    })
}

impl Parser<'_> {
    pub(super) fn path(&mut self) -> Result<Expr, String> {
        let (start, mut steps) = match self.peek() {
            Some(Token::Slash) => (Start::Root, Vec::new()),
            Some(Token::DoubleSlash) => (Start::Root, vec![anywhere()]),
            _ if self.starts_primary() => return self.filter_path(),
            _ => return self.path_from(Start::Context, Vec::new()),
        };
        self.at += 1;
        if steps.is_empty() && !self.starts_step() {
            return Ok(Expr::Path(Path { start, steps }));
        }
        steps.push(self.step()?);
        self.path_from(start, steps)
    }

    /// The rest of a path: steps separated by `/` or `//`. With no steps
    /// yet, the first one is read without a separator.
    fn path_from(&mut self, start: Start, mut steps: Vec<Step>) -> Result<Expr, String> {
        if steps.is_empty() && matches!(start, Start::Context) {
            steps.push(self.step()?);
        }
        loop {
            if self.eat(&Token::DoubleSlash) {
                steps.push(anywhere());
            } else if !self.eat(&Token::Slash) {
                break;
            }
            steps.push(self.step()?);
        }
        Ok(Expr::Path(Path { start, steps }))
    }

    fn filter_path(&mut self) -> Result<Expr, String> {
        let primary = self.primary()?;
        let predicates = self.predicates()?;
        let more = matches!(self.peek(), Some(Token::Slash | Token::DoubleSlash));
        if predicates.is_empty() && !more {
            return Ok(primary);
        }
        self.path_from(Start::Filter(Box::new(primary), predicates), Vec::new())
    }

    fn starts_primary(&self) -> bool {
        match self.peek() {
            Some(Token::LParen | Token::Literal(_) | Token::Number(_) | Token::Dollar) => true,
            Some(Token::Name(name)) => {
                self.peek_at(1) == Some(&Token::LParen) && !NODE_TYPES.contains(&name.as_str())
            }
            _ => false,
        }
    }

    fn starts_step(&self) -> bool {
        let step = Token::Name(String::new());
        matches!(
            self.peek(),
            Some(Token::Star | Token::At | Token::Dot | Token::DotDot)
        ) || self.peek().map(std::mem::discriminant) == Some(std::mem::discriminant(&step))
    }

    fn step(&mut self) -> Result<Step, String> {
        if self.eat(&Token::Dot) {
            let (axis, test) = (Axis::SelfNode, NodeTest::AnyNode);
            let predicates = Vec::new();
            return Ok(Step {
                axis,
                test,
                predicates,
            });
        }
        if self.eat(&Token::DotDot) {
            return Err("the `parent` axis is not supported".to_string());
        }
        let axis = self.axis()?;
        Ok(Step {
            axis,
            test: self.node_test()?,
            predicates: self.predicates()?,
        })
    }

    fn axis(&mut self) -> Result<Axis, String> {
        if self.eat(&Token::At) {
            return Ok(Axis::Attribute);
        }
        match (self.peek().cloned(), self.peek_at(1)) {
            (Some(Token::Name(name)), Some(Token::Axis)) => {
                self.at += 2;
                axis(&name)
            }
            _ => Ok(Axis::Child),
        }
    }

    fn node_test(&mut self) -> Result<NodeTest, String> {
        let token = self.peek().cloned();
        self.at += 1;
        match token {
            Some(Token::Star) => Ok(NodeTest::AnyName),
            Some(Token::Name(name)) if self.eat(&Token::LParen) => {
                self.expect(&Token::RParen)?;
                node_type(&name)
            }
            Some(Token::Name(name)) => self.name_test(&name),
            other => Err(format!("expected a node test, found {other:?}")),
        }
    }

    fn name_test(&self, name: &str) -> Result<NodeTest, String> {
        let Some((prefix, local)) = name.split_once(':') else {
            return Ok(NodeTest::Name(None, name.to_string()));
        };
        let declared = self.namespaces.iter().find(|(p, _)| p == prefix);
        let (_, uri) =
            declared.ok_or(format!("the namespace prefix `{prefix}` is not declared"))?;
        Ok(match local {
            "*" => NodeTest::Namespace(uri.clone()),
            local => NodeTest::Name(Some(uri.clone()), local.to_string()),
        })
    }

    fn predicates(&mut self) -> Result<Vec<Expr>, String> {
        let mut out = Vec::new();
        while self.eat(&Token::LBracket) {
            out.push(self.expr()?);
            self.expect(&Token::RBracket)?;
        }
        Ok(out)
    }
}

fn node_type(name: &str) -> Result<NodeTest, String> {
    Ok(match name {
        "text" => NodeTest::Text,
        "comment" => NodeTest::Comment,
        "processing-instruction" => NodeTest::ProcessingInstruction,
        "node" => NodeTest::AnyNode,
        other => return Err(format!("`{other}()` is not a node test")),
    })
}
