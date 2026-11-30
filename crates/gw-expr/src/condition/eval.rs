use super::ast::{Expr, Operand};
use super::compare::compare;
use gw_core::{Value, Variables};

pub fn eval(expr: &Expr, vars: &dyn Variables) -> bool {
    match expr {
        Expr::And(a, b) => eval(a, vars) && eval(b, vars),
        Expr::Or(a, b) => eval(a, vars) || eval(b, vars),
        Expr::Not(inner) => !eval(inner, vars),
        Expr::Truthy(operand) => resolve(operand, vars).as_bool().unwrap_or(false),
        Expr::Cmp(c) => {
            let (left, right) = (resolve(&c.left, vars), resolve(&c.right, vars));
            compare(&left, c.op, &right, c.compiled.as_ref())
        }
    }
}

/// An unset variable is null.
fn resolve(operand: &Operand, vars: &dyn Variables) -> Value {
    match operand {
        Operand::Lit(value) => value.clone(),
        Operand::Var(name) => vars.get(name).unwrap_or(Value::Null),
    }
}
