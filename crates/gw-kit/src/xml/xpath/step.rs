//! Location paths: axes, node tests and predicates.

use super::ast::{Axis, Expr, NodeTest, Path, Start, Step};
use super::eval::{eval, Context};
use super::node::XNode;
use super::value::Value;
use gw_core::Variables;

pub fn select<'a, 'i>(path: &Path, ctx: &Context<'a, 'i>) -> Vec<XNode<'a, 'i>> {
    let mut nodes = match &path.start {
        Start::Root => vec![XNode::Tree(ctx.node.tree().document().root())],
        Start::Context => vec![ctx.node],
        Start::Filter(expr, predicates) => filtered(expr, predicates, ctx),
    };
    for step in &path.steps {
        let found = nodes
            .iter()
            .flat_map(|node| apply(step, *node, ctx.vars))
            .collect();
        nodes = in_document_order(found);
    }
    nodes
}

/// Sorted into document order, each node once.
pub fn in_document_order<'a, 'i>(mut nodes: Vec<XNode<'a, 'i>>) -> Vec<XNode<'a, 'i>> {
    nodes.sort_by_key(XNode::order);
    nodes.dedup_by_key(|node| node.order());
    nodes
}

fn filtered<'a, 'i>(expr: &Expr, predicates: &[Expr], ctx: &Context<'a, 'i>) -> Vec<XNode<'a, 'i>> {
    let Value::Nodes(nodes) = eval(expr, ctx) else {
        return Vec::new();
    };
    let keep = |nodes, predicate| keep(nodes, predicate, ctx.vars);
    predicates.iter().fold(nodes, keep)
}

fn apply<'a, 'i>(step: &Step, node: XNode<'a, 'i>, vars: &'a dyn Variables) -> Vec<XNode<'a, 'i>> {
    let mut nodes = along(step.axis, node);
    nodes.retain(|candidate| matches(&step.test, candidate, step.axis));
    let keep = |nodes, predicate| keep(nodes, predicate, vars);
    step.predicates.iter().fold(nodes, keep)
}

/// The nodes a predicate holds for. A number is a position test.
fn keep<'a, 'i>(
    nodes: Vec<XNode<'a, 'i>>,
    predicate: &Expr,
    vars: &'a dyn Variables,
) -> Vec<XNode<'a, 'i>> {
    let size = nodes.len();
    let holds = |(index, node): &(usize, XNode<'a, 'i>)| {
        let position = index + 1;
        let ctx = Context {
            node: *node,
            position,
            size,
            vars,
        };
        match eval(predicate, &ctx) {
            Value::Number(number) => number == position as f64,
            other => other.boolean(),
        }
    };
    let kept = nodes.into_iter().enumerate().filter(holds);
    kept.map(|(_, node)| node).collect()
}

fn along<'a, 'i>(axis: Axis, node: XNode<'a, 'i>) -> Vec<XNode<'a, 'i>> {
    let XNode::Tree(tree) = node else {
        let keeps_self = matches!(axis, Axis::SelfNode | Axis::DescendantOrSelf);
        return if keeps_self { vec![node] } else { Vec::new() };
    };
    match axis {
        Axis::Child => tree.children().map(XNode::Tree).collect(),
        Axis::Descendant => tree.descendants().skip(1).map(XNode::Tree).collect(),
        Axis::DescendantOrSelf => tree.descendants().map(XNode::Tree).collect(),
        Axis::SelfNode => vec![node],
        Axis::Attribute => (0..tree.attributes().len())
            .map(|index| XNode::Attr(tree, index))
            .collect(),
    }
}

/// A name test matches the axis's principal node type: attributes on the
/// attribute axis, elements elsewhere.
fn matches(test: &NodeTest, node: &XNode, axis: Axis) -> bool {
    let tree = node.tree();
    let is_attribute = matches!(node, XNode::Attr(..));
    let principal = match axis {
        Axis::Attribute => is_attribute,
        _ => !is_attribute && tree.is_element(),
    };
    match test {
        NodeTest::AnyNode => true,
        NodeTest::Text => !is_attribute && tree.is_text(),
        NodeTest::Comment => !is_attribute && tree.is_comment(),
        NodeTest::ProcessingInstruction => !is_attribute && tree.is_pi(),
        NodeTest::AnyName => principal,
        NodeTest::Namespace(uri) => principal && node.namespace() == Some(uri.as_str()),
        NodeTest::Name(uri, local) => {
            principal && node.local_name() == local && node.namespace() == uri.as_deref()
        }
    }
}
