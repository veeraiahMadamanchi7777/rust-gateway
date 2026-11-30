use super::faults::{EXECUTION_FAILED, UNABLE_TO_CAST};
use gw_core::{ConfigError, Value};
use gw_kit::{ElementReader, FaultDef};
use serde_json::Value as Json;
use serde_json_path::JsonPath;

/// A `<Variable>` under `<JSONPayload>`.
pub struct JsonVariable {
    name: String,
    kind: String,
    path: JsonPath,
}

/// A fault with its two message arguments.
type Failure = (FaultDef, (String, String));

pub fn parse_all(reader: ElementReader<'_>) -> Result<Vec<JsonVariable>, ConfigError> {
    let Some(payload) = reader.child("JSONPayload") else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for variable in payload.children("Variable") {
        let name = variable
            .attr("name")
            .ok_or_else(|| payload.error("Variable", "needs a `name` attribute"))?;
        let path = JsonPath::parse(variable.required("JSONPath")?)
            .map_err(|e| variable.error("JSONPath", &format!("is not a valid JSONPath: {e}")))?;
        out.push(JsonVariable {
            name: name.to_string(),
            kind: variable.attr("type").unwrap_or("string").to_lowercase(),
            path,
        });
    }
    Ok(out)
}

/// Evaluate every variable's path. A path that selects nothing creates no
/// variable.
pub fn extract(variables: &[JsonVariable], text: &str) -> Result<Vec<(String, Value)>, Failure> {
    let failed = |reason: &str| (EXECUTION_FAILED, (reason.to_string(), String::new()));
    if text.trim().is_empty() {
        return Err(failed("the JSON payload is empty"));
    }
    let json: Json = serde_json::from_str(text).map_err(|e| failed(&e.to_string()))?;
    let mut out = Vec::new();
    for variable in variables {
        let nodes = variable.path.query(&json).all();
        let selected = match nodes.as_slice() {
            [] => continue,
            [one] => (*one).clone(),
            many => Json::Array(many.iter().map(|n| (*n).clone()).collect()),
        };
        out.push((variable.name.clone(), cast(&selected, &variable.kind)?));
    }
    Ok(out)
}

fn text_of(json: &Json) -> String {
    match json {
        Json::String(s) => s.clone(),
        other => other.to_string(),
    }
}

fn cast(json: &Json, kind: &str) -> Result<Value, Failure> {
    let text = text_of(json);
    let value = match kind {
        "integer" | "long" => text.trim().parse().ok().map(Value::Int),
        "float" | "double" => text.trim().parse().ok().map(Value::Float),
        "boolean" => text.trim().parse().ok().map(Value::Bool),
        _ => Some(Value::Str(text.clone())),
    };
    value.ok_or((UNABLE_TO_CAST, (text, kind.to_string())))
}
