//! MuleSoft policy configurations nest objects (a CORS origin group, a
//! rate limit, a claim). The core reports the top level's unread fields;
//! these helpers do the same for a nested object.

use crate::prelude::*;
use serde_json::Value;

/// After reading a nested object: its unread fields are reported as
/// `` `<what>.<field>` was not translated``, a field of the wrong type
/// refuses the policy.
pub fn done(out: &mut Out, what: &str, fields: &Fields) -> Result<(), Skip> {
    if let Some(problem) = fields.problems().first() {
        return Err(Skip::because(format!("in `{what}`: {problem}")));
    }
    for name in fields.unread() {
        out.approximated(format!("`{what}.{name}` was not translated"));
    }
    Ok(())
}

/// The objects of a list field, each with its own tracking.
pub fn objects(cfg: &mut Fields, name: &str) -> Result<Vec<Fields>, Skip> {
    let list = match cfg.value(name) {
        None => return Ok(Vec::new()),
        Some(Value::Array(items)) => items,
        Some(_) => return Err(Skip::because(format!("`{name}` is not a list"))),
    };
    let object = |item: &Value| match item.is_object() {
        true => Ok(Fields::new(item)),
        false => Err(Skip::because(format!(
            "an entry of `{name}` is not an object"
        ))),
    };
    list.iter().map(object).collect()
}
