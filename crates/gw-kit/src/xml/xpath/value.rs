//! XPath's four value types and the conversions between them.

use super::ast::BinOp;
use super::node::XNode;

#[derive(Debug, Clone)]
pub enum Value<'a, 'i> {
    Nodes(Vec<XNode<'a, 'i>>),
    Text(String),
    Number(f64),
    Boolean(bool),
}

impl Value<'_, '_> {
    /// `string()`: a node-set is the string-value of its first node.
    pub fn text(&self) -> String {
        match self {
            Value::Nodes(nodes) => nodes.first().map(XNode::string_value).unwrap_or_default(),
            Value::Text(text) => text.clone(),
            Value::Number(number) => number_text(*number),
            Value::Boolean(flag) => flag.to_string(),
        }
    }

    /// `number()`.
    pub fn number(&self) -> f64 {
        match self {
            Value::Number(number) => *number,
            Value::Boolean(flag) => f64::from(u8::from(*flag)),
            other => text_number(&other.text()),
        }
    }

    /// `boolean()`.
    pub fn boolean(&self) -> bool {
        match self {
            Value::Nodes(nodes) => !nodes.is_empty(),
            Value::Text(text) => !text.is_empty(),
            Value::Number(number) => *number != 0.0 && !number.is_nan(),
            Value::Boolean(flag) => *flag,
        }
    }
}

/// A number as XPath writes it: no decimal point for whole numbers.
pub fn number_text(number: f64) -> String {
    if number.is_nan() {
        return "NaN".to_string();
    }
    if number.is_infinite() {
        let sign = if number < 0.0 { "-" } else { "" };
        return format!("{sign}Infinity");
    }
    number.to_string()
}

/// Text as a number: optional minus, digits, optional fraction; else NaN.
pub fn text_number(text: &str) -> f64 {
    let text = text.trim();
    let digits = text.strip_prefix('-').unwrap_or(text);
    let well_formed = !digits.is_empty()
        && digits != "."
        && digits.chars().all(|c| c.is_ascii_digit() || c == '.')
        && digits.matches('.').count() <= 1;
    match well_formed {
        true => text.parse().unwrap_or(f64::NAN),
        false => f64::NAN,
    }
}

/// `=`, `!=`, `<`, `<=`, `>`, `>=`. A node-set compares true when any of
/// its nodes does.
pub fn compare(op: BinOp, left: &Value, right: &Value) -> bool {
    let text = |node: &XNode| Value::Text(node.string_value());
    match (left, right) {
        (Value::Nodes(a), Value::Nodes(b)) => a
            .iter()
            .any(|x| b.iter().any(|y| atomic(op, &text(x), &text(y)))),
        (Value::Nodes(nodes), other) => nodes_against(op, nodes, other),
        (other, Value::Nodes(nodes)) => nodes_against(flip(op), nodes, other),
        _ => atomic(op, left, right),
    }
}

fn nodes_against(op: BinOp, nodes: &[XNode], other: &Value) -> bool {
    if matches!(other, Value::Boolean(_)) {
        return atomic(op, &Value::Boolean(!nodes.is_empty()), other);
    }
    nodes
        .iter()
        .any(|node| atomic(op, &Value::Text(node.string_value()), other))
}

fn flip(op: BinOp) -> BinOp {
    match op {
        BinOp::Lt => BinOp::Gt,
        BinOp::Le => BinOp::Ge,
        BinOp::Gt => BinOp::Lt,
        BinOp::Ge => BinOp::Le,
        other => other,
    }
}

fn atomic(op: BinOp, left: &Value, right: &Value) -> bool {
    if matches!(op, BinOp::Eq | BinOp::Ne) {
        let same = match (left, right) {
            (Value::Boolean(_), _) | (_, Value::Boolean(_)) => left.boolean() == right.boolean(),
            (Value::Number(_), _) | (_, Value::Number(_)) => left.number() == right.number(),
            _ => left.text() == right.text(),
        };
        return same == (op == BinOp::Eq);
    }
    let (a, b) = (left.number(), right.number());
    match op {
        BinOp::Lt => a < b,
        BinOp::Le => a <= b,
        BinOp::Gt => a > b,
        _ => a >= b,
    }
}
