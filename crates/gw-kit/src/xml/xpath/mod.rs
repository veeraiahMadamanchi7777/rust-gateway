//! An XPath 1.0 evaluator over `roxmltree`, written for the expressions
//! Apigee policies carry (`<XPath>` in ExtractVariables and
//! RegularExpressionProtection).
//!
//! Supported: the whole expression grammar (`or`, `and`, comparisons,
//! arithmetic, unary minus, `|`, filter expressions with predicates);
//! location paths, absolute, relative and abbreviated (`//`, `.`, `@`,
//! `*`), on the axes `child`, `descendant`, `descendant-or-self`, `self`
//! and `attribute`; the node tests `name`, `prefix:name`, `prefix:*`,
//! `*`, `text()`, `comment()`, `processing-instruction()` and `node()`;
//! namespace prefixes declared by the policy; the core function library;
//! flow variable references (`$request.header.age`), read when the
//! expression is evaluated (`evaluate_with`).
//!
//! Not supported, and refused when the expression is compiled: the axes
//! `parent` (and `..`), `ancestor`, `ancestor-or-self`, `following`,
//! `following-sibling`, `preceding`, `preceding-sibling` and `namespace`
//! (Apigee documents the first four families as unsupported too); the functions `id()` and `lang()`; a
//! `processing-instruction('target')` test with an argument.

mod ast;
mod eval;
mod functions;
mod lexer;
mod node;
mod parser;
mod parser_path;
mod step;
mod string_functions;
mod value;

use eval::{eval, Context};
use node::XNode;
use value::Value;

/// A parsed XML document to evaluate expressions against.
pub struct XmlDoc<'i>(roxmltree::Document<'i>);

impl<'i> XmlDoc<'i> {
    /// Parse a document. A DTD is refused, so entity expansion attacks
    /// and external entities cannot reach the evaluator.
    pub fn parse(text: &'i str) -> Result<Self, String> {
        let text = text.trim_start_matches('\u{feff}');
        roxmltree::Document::parse(text)
            .map(XmlDoc)
            .map_err(|error| error.to_string())
    }
}

/// A compiled expression.
#[derive(Debug, Clone)]
pub struct XPath {
    source: String,
    expr: ast::Expr,
}

/// A node an expression selected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct XmlNode {
    /// The string-value: an element's text, an attribute's value.
    pub text: String,
    /// The node as XML, taken from the document as it was written.
    pub xml: String,
}

/// What an expression evaluated to.
#[derive(Debug, Clone, PartialEq)]
pub enum XValue {
    /// A node-set, in document order.
    Nodes(Vec<XmlNode>),
    Text(String),
    Number(f64),
    Boolean(bool),
}

impl XPath {
    /// Compile an expression. `namespaces` are the declared `(prefix,
    /// URI)` pairs; a prefix that is not among them is an error.
    pub fn compile(source: &str, namespaces: &[(String, String)]) -> Result<Self, String> {
        Ok(XPath {
            source: source.trim().to_string(),
            expr: parser::parse(source, namespaces)?,
        })
    }

    pub fn source(&self) -> &str {
        &self.source
    }

    /// Whether the expression is a path or a union, whose result is
    /// always a node-set.
    pub fn selects_nodes(&self) -> bool {
        matches!(self.expr, ast::Expr::Path(_) | ast::Expr::Union(..))
    }

    /// Evaluate with the document itself as the context node; a
    /// variable reference reads "".
    pub fn evaluate(&self, document: &XmlDoc) -> XValue {
        self.evaluate_with(document, &NoVariables)
    }

    /// Evaluate, reading `$name` from `vars`.
    pub fn evaluate_with(&self, document: &XmlDoc, vars: &dyn gw_core::Variables) -> XValue {
        let ctx = Context {
            node: XNode::Tree(document.0.root()),
            position: 1,
            size: 1,
            vars,
        };
        match eval(&self.expr, &ctx) {
            Value::Nodes(nodes) => XValue::Nodes(nodes.iter().map(owned).collect()),
            Value::Text(text) => XValue::Text(text),
            Value::Number(number) => XValue::Number(number),
            Value::Boolean(flag) => XValue::Boolean(flag),
        }
    }
}

struct NoVariables;

impl gw_core::Variables for NoVariables {
    fn get(&self, _: &str) -> Option<gw_core::Value> {
        None
    }
}

fn owned(node: &XNode) -> XmlNode {
    XmlNode {
        text: node.string_value(),
        xml: node.xml(),
    }
}

impl XValue {
    /// The value as XPath's `string()` gives it: for a node-set, the
    /// string-value of its first node.
    pub fn text(&self) -> String {
        match self {
            XValue::Nodes(nodes) => nodes.first().map(|n| n.text.clone()).unwrap_or_default(),
            XValue::Text(text) => text.clone(),
            XValue::Number(number) => value::number_text(*number),
            XValue::Boolean(flag) => flag.to_string(),
        }
    }

    /// The value as XPath's `number()` gives it; NaN when it is not one.
    pub fn number(&self) -> f64 {
        match self {
            XValue::Number(number) => *number,
            XValue::Boolean(flag) => f64::from(u8::from(*flag)),
            other => value::text_number(&other.text()),
        }
    }

    /// The value as XPath's `boolean()` gives it.
    pub fn boolean(&self) -> bool {
        match self {
            XValue::Nodes(nodes) => !nodes.is_empty(),
            XValue::Text(text) => !text.is_empty(),
            XValue::Number(number) => *number != 0.0 && !number.is_nan(),
            XValue::Boolean(flag) => *flag,
        }
    }

    /// The selected nodes; `None` when the value is not a node-set.
    pub fn nodes(&self) -> Option<&[XmlNode]> {
        match self {
            XValue::Nodes(nodes) => Some(nodes),
            _ => None,
        }
    }

    /// True for a node-set that selected nothing.
    pub fn is_empty_nodes(&self) -> bool {
        matches!(self, XValue::Nodes(nodes) if nodes.is_empty())
    }
}
