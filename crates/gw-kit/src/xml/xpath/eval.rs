//! Evaluates a parsed expression against a context node.

use super::ast::{BinOp, Expr};
use super::node::XNode;
use super::value::{compare, Value};
use super::{functions, step};

/// The context an expression is evaluated in: a node, its position in the
/// node list being filtered (from 1) and the size of that list.
#[derive(Clone, Copy)]
pub struct Context<'a, 'i> {
    pub node: XNode<'a, 'i>,
    pub position: usize,
    pub size: usize,
    /// The flow variables `$name` reads; an unresolved one is "".
    pub vars: &'a dyn gw_core::Variables,
}

pub fn eval<'a, 'i>(expr: &Expr, ctx: &Context<'a, 'i>) -> Value<'a, 'i> {
    match expr {
        Expr::Binary(op, left, right) => binary(*op, left, right, ctx),
        Expr::Negate(inner) => Value::Number(-eval(inner, ctx).number()),
        Expr::Union(left, right) => union(eval(left, ctx), eval(right, ctx)),
        Expr::Literal(text) => Value::Text(text.clone()),
        Expr::Number(number) => Value::Number(*number),
        Expr::Call(name, args) => functions::call(name, args, ctx),
        Expr::Path(path) => Value::Nodes(step::select(path, ctx)),
        Expr::Variable(name) => {
            let found = ctx.vars.get(name).filter(|v| !v.is_null());
            Value::Text(found.map(|v| v.to_string()).unwrap_or_default())
        }
    }
}

fn binary<'a, 'i>(op: BinOp, left: &Expr, right: &Expr, ctx: &Context<'a, 'i>) -> Value<'a, 'i> {
    match op {
        BinOp::Or => Value::Boolean(eval(left, ctx).boolean() || eval(right, ctx).boolean()),
        BinOp::And => Value::Boolean(eval(left, ctx).boolean() && eval(right, ctx).boolean()),
        BinOp::Add | BinOp::Sub | BinOp::Mul | BinOp::Div | BinOp::Mod => {
            let (a, b) = (eval(left, ctx).number(), eval(right, ctx).number());
            Value::Number(arithmetic(op, a, b))
        }
        _ => Value::Boolean(compare(op, &eval(left, ctx), &eval(right, ctx))),
    }
}

fn arithmetic(op: BinOp, a: f64, b: f64) -> f64 {
    match op {
        BinOp::Add => a + b,
        BinOp::Sub => a - b,
        BinOp::Mul => a * b,
        BinOp::Div => a / b,
        _ => a % b,
    }
}

/// The nodes of both operands in document order. An operand that is not
/// a node-set adds nothing.
fn union<'a, 'i>(left: Value<'a, 'i>, right: Value<'a, 'i>) -> Value<'a, 'i> {
    let mut nodes = Vec::new();
    for value in [left, right] {
        if let Value::Nodes(found) = value {
            nodes.extend(found);
        }
    }
    Value::Nodes(step::in_document_order(nodes))
}
