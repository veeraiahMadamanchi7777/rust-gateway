//! What an export says about its API before its methods are read: the
//! proxy name, the API id and stage from the server URL, and the base
//! path. The AWS CLI output read next (stages, base path mappings) names
//! APIs by id; it may change the base path and give stage variables.

use super::clean;
use super::template::Definition;
use serde_json::Value;
use std::collections::BTreeMap;

/// One API as the reader found it.
#[derive(Debug, Clone, Default)]
pub(crate) struct ApiSeen {
    /// The proxy name, from `info.title`.
    pub name: String,
    /// The API id from the server URL (`a1b2c3d4e5`).
    pub id: Option<String>,
    /// The stage the export was made from, when the server URL says.
    pub stage: Option<String>,
    /// `/prod`; `/orders` once a base path mapping says so.
    pub base_path: String,
    /// The variables of the export's stage, once the stages are read.
    pub variables: BTreeMap<String, String>,
    /// The API's own `security`, for methods without one.
    pub security: Value,
    /// `components.securitySchemes`.
    pub schemes: Value,
    /// What its template says that is not read.
    pub notes: Vec<String>,
    /// `x-amazon-apigateway-request-validators`.
    pub validators: Value,
    /// The validator of methods that name none.
    pub validator: Option<String>,
    /// True when the definition comes from a template.
    pub template: bool,
    /// The definition's `openapi` version, as written.
    pub openapi: String,
}

impl ApiSeen {
    /// True when a file name names this API, by id or by name.
    pub fn named_in(&self, file: &str) -> bool {
        let by_id = self
            .id
            .as_ref()
            .is_some_and(|id| file.contains(id.as_str()));
        by_id || file.contains(&self.name)
    }
}

/// `https://<id>.execute-api.<region>.amazonaws.com/{basePath}` with the
/// variable's default, or any URL's path: base path, id and stage.
fn server(doc: &Value) -> (String, Option<String>, Option<String>) {
    let first = &doc["servers"][0];
    let url = first["url"].as_str().unwrap_or_default();
    let default = first["variables"]["basePath"]["default"].as_str();
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    let path = path.replace("{basePath}", default.unwrap_or_default());
    let path = format!("/{}", path.trim_matches('/'));
    let id = host
        .contains(".execute-api.")
        .then(|| host.split('.').next().unwrap_or_default().to_string());
    let stage = match (&id, path.as_str()) {
        (Some(_), "/") => Some("$default".to_string()),
        (Some(_), path) => Some(path.trim_matches('/').to_string()),
        (None, _) => None,
    };
    (path, id, stage)
}

fn name(doc: &Value, file: &str) -> String {
    let title = doc["info"]["title"].as_str().unwrap_or_default();
    let stem = file.rsplit_once('.').map_or(file, |(stem, _)| stem);
    match clean(title).is_empty() {
        true => clean(stem),
        false => clean(title),
    }
}

/// The stage a template deploys the API to: its base path is the
/// stage's, but `/` for `$default`.
fn staged(seen: &mut ApiSeen, stage: &str) {
    seen.base_path = match stage {
        "$default" => "/".into(),
        stage => format!("/{stage}"),
    };
    seen.stage = Some(stage.to_string());
}

/// The API of one definition, before its methods are read.
pub fn seen(found: &Definition) -> ApiSeen {
    let doc = &found.doc;
    let (base_path, id, stage) = server(doc);
    let named = found.name.as_deref().map(clean);
    let mut seen = ApiSeen {
        name: named.unwrap_or_else(|| name(doc, &found.file)),
        id,
        stage,
        base_path,
        variables: found.variables.iter().cloned().collect(),
        security: doc["security"].clone(),
        schemes: doc["components"]["securitySchemes"].clone(),
        notes: found.notes.clone(),
        validators: doc["x-amazon-apigateway-request-validators"].clone(),
        validator: doc["x-amazon-apigateway-request-validator"]
            .as_str()
            .map(str::to_string),
        template: found.name.is_some(),
        openapi: match &doc["openapi"] {
            Value::String(version) => version.clone(),
            other => other.to_string(),
        },
    };
    if let Some(stage) = &found.stage {
        staged(&mut seen, stage);
    }
    seen
}

/// The API a file of AWS CLI output belongs to: the one its name names,
/// or the only one.
pub fn owner(file: &str, apis: &[ApiSeen]) -> Option<usize> {
    let named: Vec<usize> = (0..apis.len())
        .filter(|i| apis[*i].named_in(file))
        .collect();
    match (named.as_slice(), apis.len()) {
        ([one], _) => Some(*one),
        (_, 1) => Some(0),
        _ => None,
    }
}
