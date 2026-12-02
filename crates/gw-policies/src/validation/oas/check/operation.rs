//! The operation a message is validated against: its path, then its verb.

use super::super::spec::Spec;
use super::super::subject::Subject;
use serde_json::Value;

/// The operations a path item may define (OpenAPI 3.0, Path Item Object).
const VERBS: [&str; 8] = [
    "get", "put", "post", "delete", "options", "head", "patch", "trace",
];

pub struct Operation<'a> {
    /// The key under `paths`, such as `/pets/{petId}`.
    pub template: &'a str,
    /// The path item, whose `parameters` apply to every operation.
    pub item: &'a Value,
    pub op: &'a Value,
    /// The values in the request path of the template's variables, raw.
    pub path_values: Vec<(String, String)>,
}

/// The reasons follow the one Apigee's page shows:
/// `POST operation not allowed on path '/persons/13'.`
pub fn find<'a>(spec: &'a Spec, subject: &Subject) -> Result<Operation<'a>, String> {
    let path = &subject.path;
    let Some((route, path_values)) = spec.routes.find(path) else {
        return Err(format!("No API path found that matches request '{path}'."));
    };
    let item = spec.deref(&spec.doc["paths"][&route.template]);
    let verb = subject.verb.as_str();
    let op = item.get(verb).filter(|_| VERBS.contains(&verb));
    let Some(op) = op else {
        let verb = verb.to_ascii_uppercase();
        return Err(format!("{verb} operation not allowed on path '{path}'."));
    };
    Ok(Operation {
        template: &route.template,
        item,
        op: spec.deref(op),
        path_values,
    })
}
