use gw_core::{Value, Variables};
use gw_expr::Template;
use std::cell::RefCell;

/// Remembers the variables a template asked for and did not find.
struct Tracking<'a> {
    inner: &'a dyn Variables,
    missing: RefCell<Vec<String>>,
}

impl Variables for Tracking<'_> {
    fn get(&self, name: &str) -> Option<Value> {
        let found = self.inner.get(name).filter(|v| !v.is_null());
        if found.is_none() {
            self.missing.borrow_mut().push(name.to_string());
        }
        found
    }
}

/// Render a template, failing with the name of the first variable that is
/// unresolved and has no default. This is what policies do when
/// `IgnoreUnresolvedVariables` is false.
pub fn render_strict(template: &Template, vars: &dyn Variables) -> Result<String, String> {
    let tracking = Tracking {
        inner: vars,
        missing: RefCell::default(),
    };
    let text = template.render(&tracking);
    let has_default = |name: &String| template.source().contains(&format!("{{{name}:"));
    match tracking
        .missing
        .into_inner()
        .into_iter()
        .find(|n| !has_default(n))
    {
        Some(name) => Err(name),
        None => Ok(text),
    }
}

/// Render leniently or strictly, by the policy's `IgnoreUnresolvedVariables`.
pub fn render_checked(
    template: &Template,
    vars: &dyn Variables,
    ignore_unresolved: bool,
) -> Result<String, String> {
    if ignore_unresolved {
        Ok(template.render(vars))
    } else {
        render_strict(template, vars)
    }
}
