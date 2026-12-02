//! Parameters (Apigee's page, "What content is validated?"): required path,
//! query, header and cookie parameters must be present, their values must
//! match their schemas, and, as `<AllowUnspecifiedParameters>` says,
//! parameters the specification does not define may be refused.

pub mod coerce;
mod extract;
mod unspecified;

use super::super::config::Options;
use super::super::schema::Validator;
use super::super::spec::Spec;
use super::operation::Operation;
use gw_core::Message;
use serde_json::Value;

/// One parameter definition, with `$ref` followed.
pub struct Param<'a> {
    pub name: &'a str,
    pub location: &'a str,
    pub def: &'a Value,
}

impl Param<'_> {
    fn flag(&self, key: &str) -> Option<bool> {
        self.def.get(key).and_then(Value::as_bool)
    }

    /// OpenAPI 3.0 defaults: `form` for query and cookie, `simple` for
    /// path and header; `explode` true for `form` only.
    fn style(&self) -> (&str, bool) {
        let default = match self.location {
            "query" | "cookie" => "form",
            _ => "simple",
        };
        let style = self
            .def
            .get("style")
            .and_then(Value::as_str)
            .unwrap_or(default);
        (style, self.flag("explode").unwrap_or(style == "form"))
    }
}

/// The path item's parameters, then the operation's, which replace a path
/// item parameter of the same name and location.
pub fn declared<'a>(spec: &'a Spec, op: &Operation<'a>) -> Vec<Param<'a>> {
    let list = |owner: &'a Value| owner.get("parameters").and_then(Value::as_array);
    let mut params: Vec<Param<'a>> = Vec::new();
    let all = [op.item, op.op].into_iter().filter_map(list).flatten();
    for def in all.map(|p| spec.deref(p)) {
        let field = |key: &str| def.get(key).and_then(Value::as_str).unwrap_or_default();
        let (name, location) = (field("name"), field("in"));
        params.retain(|p| !(p.location == location && same_name(location, p.name, name)));
        params.push(Param {
            name,
            location,
            def,
        });
    }
    params
}

fn same_name(location: &str, a: &str, b: &str) -> bool {
    match location {
        "header" => a.eq_ignore_ascii_case(b),
        _ => a == b,
    }
}

pub fn validate(
    spec: &Spec,
    op: &Operation,
    message: &Message,
    options: &Options,
) -> Result<(), String> {
    let params = declared(spec, op);
    let validator = Validator::new(spec);
    for param in &params {
        one(&validator, spec, op, message, param)?;
    }
    unspecified::check(spec, op, &params, message, options)
}

fn one(
    validator: &Validator,
    spec: &Spec,
    op: &Operation,
    message: &Message,
    param: &Param,
) -> Result<(), String> {
    let required = param.location == "path" || param.flag("required") == Some(true);
    let Some(raw) = extract::raw(op, message, param) else {
        return match required {
            true => Err(missing(param, op.template)),
            false => Ok(()),
        };
    };
    let empty = raw.iter().all(String::is_empty);
    let Some(schema) = param.def.get("schema") else {
        return Ok(());
    };
    if empty && param.flag("allowEmptyValue") == Some(true) {
        return Ok(());
    }
    let (style, explode) = param.style();
    let value = coerce::value(spec, schema, &raw, style, explode);
    let place = format!("{} parameter '{}'", param.location, param.name);
    validator.validate(schema, &value, &place)
}

fn missing(param: &Param, template: &str) -> String {
    let kind = match param.location {
        "query" => "Query parameter",
        "header" => "Header",
        "cookie" => "Cookie",
        _ => "Path parameter",
    };
    let name = param.name;
    format!("{kind} '{name}' is required on path '{template}' but not found in request.")
}
