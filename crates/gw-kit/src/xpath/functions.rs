//! The XPath 1.0 core function library, without `id()` and `lang()`.

use super::ast::Expr;
use super::eval::{eval, Context};
use super::node::XNode;
use super::string_functions::string_function;
use super::value::Value;

/// Every function with the fewest and the most arguments it takes.
const FUNCTIONS: [(&str, usize, usize); 25] = [
    ("last", 0, 0),
    ("position", 0, 0),
    ("count", 1, 1),
    ("local-name", 0, 1),
    ("namespace-uri", 0, 1),
    ("name", 0, 1),
    ("string", 0, 1),
    ("concat", 2, usize::MAX),
    ("starts-with", 2, 2),
    ("contains", 2, 2),
    ("substring-before", 2, 2),
    ("substring-after", 2, 2),
    ("substring", 2, 3),
    ("string-length", 0, 1),
    ("normalize-space", 0, 1),
    ("translate", 3, 3),
    ("boolean", 1, 1),
    ("not", 1, 1),
    ("true", 0, 0),
    ("false", 0, 0),
    ("number", 0, 1),
    ("sum", 1, 1),
    ("floor", 1, 1),
    ("ceiling", 1, 1),
    ("round", 1, 1),
];

/// Refuse an unknown function or a wrong number of arguments.
pub fn check(name: &str, args: usize) -> Result<(), String> {
    match FUNCTIONS.iter().find(|(known, ..)| *known == name) {
        None => Err(format!("the function `{name}()` is not supported")),
        Some((_, least, most)) if args < *least || args > *most => {
            Err(format!("`{name}()` does not take {args} argument(s)"))
        }
        Some(_) => Ok(()),
    }
}

pub fn call<'a, 'i>(name: &str, args: &[Expr], ctx: &Context<'a, 'i>) -> Value<'a, 'i> {
    let values: Vec<Value> = args.iter().map(|arg| eval(arg, ctx)).collect();
    node_function(name, &values, ctx)
        .or_else(|| number_function(name, &values, ctx))
        .or_else(|| string_function(name, &values, ctx))
        .unwrap_or(Value::Boolean(false))
}

/// The first node of the argument, or the context node without one.
fn subject<'a, 'i>(values: &[Value<'a, 'i>], ctx: &Context<'a, 'i>) -> Option<XNode<'a, 'i>> {
    match values.first() {
        None => Some(ctx.node),
        Some(Value::Nodes(nodes)) => nodes.first().copied(),
        Some(_) => None,
    }
}

fn node_function<'a, 'i>(
    name: &str,
    values: &[Value<'a, 'i>],
    ctx: &Context<'a, 'i>,
) -> Option<Value<'a, 'i>> {
    let named = |text: fn(&XNode) -> String| {
        let node = subject(values, ctx).filter(has_name);
        Value::Text(node.as_ref().map(text).unwrap_or_default())
    };
    Some(match name {
        "last" => Value::Number(ctx.size as f64),
        "position" => Value::Number(ctx.position as f64),
        "count" => match values.first() {
            Some(Value::Nodes(nodes)) => Value::Number(nodes.len() as f64),
            _ => Value::Number(0.0),
        },
        "local-name" => named(|node| node.local_name().to_string()),
        "namespace-uri" => named(|node| node.namespace().unwrap_or_default().to_string()),
        "name" => named(|node| node.qualified_name()),
        _ => return None,
    })
}

/// Elements, attributes and processing instructions have names.
fn has_name(node: &XNode) -> bool {
    matches!(node, XNode::Attr(..)) || node.tree().is_element() || node.tree().is_pi()
}

fn number_function<'a, 'i>(
    name: &str,
    values: &[Value<'a, 'i>],
    ctx: &Context<'a, 'i>,
) -> Option<Value<'a, 'i>> {
    let first = || match values.first() {
        Some(value) => value.clone(),
        None => Value::Nodes(vec![ctx.node]),
    };
    Some(match name {
        "boolean" => Value::Boolean(first().boolean()),
        "not" => Value::Boolean(!first().boolean()),
        "true" => Value::Boolean(true),
        "false" => Value::Boolean(false),
        "number" => Value::Number(first().number()),
        "sum" => Value::Number(sum(&first())),
        "floor" => Value::Number(first().number().floor()),
        "ceiling" => Value::Number(first().number().ceil()),
        "round" => Value::Number((first().number() + 0.5).floor()),
        _ => return None,
    })
}

fn sum(value: &Value) -> f64 {
    let Value::Nodes(nodes) = value else {
        return f64::NAN;
    };
    let number = |node: &XNode| Value::Text(node.string_value()).number();
    nodes.iter().map(number).sum()
}
