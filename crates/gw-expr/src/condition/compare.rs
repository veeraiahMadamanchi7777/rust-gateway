//! Comparison of two operand values, following the operand adaptation and
//! null-operand tables in the Apigee conditions reference.

use super::ast::Op;
use super::parser::pattern_kind;
use crate::pattern;
use gw_core::Value;
use regex::Regex;
use std::cmp::Ordering;

pub fn compare(left: &Value, op: Op, right: &Value, compiled: Option<&Regex>) -> bool {
    if let Some(result) = with_nulls(left, op, right) {
        return result;
    }
    match op {
        Op::Eq => equal(left, right),
        Op::Ne => !equal(left, right),
        Op::EqIgnoreCase => left.to_string().eq_ignore_ascii_case(&right.to_string()),
        Op::Gt => order(left, right) == Ordering::Greater,
        Op::Ge => order(left, right) != Ordering::Less,
        Op::Lt => order(left, right) == Ordering::Less,
        Op::Le => order(left, right) != Ordering::Greater,
        Op::StartsWith => left.to_string().starts_with(&right.to_string()),
        Op::Matches | Op::JavaRegex | Op::MatchesPath => matches(left, op, right, compiled),
    }
}

/// The documented result when one or both operands are null, else `None`.
fn with_nulls(left: &Value, op: Op, right: &Value) -> Option<bool> {
    match (left.is_null(), right.is_null()) {
        (true, true) => Some(matches!(op, Op::Eq | Op::EqIgnoreCase | Op::Ge | Op::Le)),
        (true, false) => Some(matches!(op, Op::Ne | Op::Gt | Op::Lt | Op::Le)),
        (false, true) => Some(matches!(op, Op::Ne | Op::Ge)),
        (false, false) => None,
    }
}

fn matches(left: &Value, op: Op, right: &Value, compiled: Option<&Regex>) -> bool {
    let text = left.to_string();
    if let Some(regex) = compiled {
        return regex.is_match(&text);
    }
    // The pattern came from a variable; an invalid pattern matches nothing.
    pattern_kind(op)
        .and_then(|kind| pattern::compile(kind, &right.to_string()).ok())
        .is_some_and(|regex| regex.is_match(&text))
}

fn equal(left: &Value, right: &Value) -> bool {
    if matches!(left, Value::Bool(_)) || matches!(right, Value::Bool(_)) {
        return matches!((left.as_bool(), right.as_bool()), (Some(a), Some(b)) if a == b);
    }
    if left.is_number() || right.is_number() {
        if let (Some(a), Some(b)) = (left.as_f64(), right.as_f64()) {
            return a == b;
        }
    }
    left.to_string() == right.to_string()
}

fn order(left: &Value, right: &Value) -> Ordering {
    if let (Some(a), Some(b)) = (left.as_f64(), right.as_f64()) {
        return a.partial_cmp(&b).unwrap_or(Ordering::Equal);
    }
    left.to_string().cmp(&right.to_string())
}
