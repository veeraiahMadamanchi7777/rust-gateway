use super::deploy_error::deploy_error;
use super::faults::{Failure, EXECUTION_FAILED, INVALID_JSON_PATH};
use super::var_type::VarType;
use gw_core::{ConfigError, Value, Variables};
use gw_expr::Template;
use gw_kit::{render_checked, ElementReader};
use serde_json::Value as Json;
use serde_json_path::JsonPath;

/// A `<JSONPath>`: compiled when the policy is built, or a message
/// template resolved and compiled on every request.
enum Path {
    Fixed(JsonPath, String),
    Template(Template),
}

/// A `<Variable>` under `<JSONPayload>`.
pub struct JsonVariable {
    name: String,
    kind: VarType,
    path: Path,
}

fn path(policy: &str, text: &str) -> Result<Path, ConfigError> {
    let failed = |e: String| deploy_error(policy, "JSONPathCompilationFailed", &e);
    if text.contains('{') {
        let template = Template::parse(text).map_err(|e| failed(e.message))?;
        return Ok(Path::Template(template));
    }
    let compiled = JsonPath::parse(text).map_err(|e| failed(format!("`{text}`: {e}")))?;
    Ok(Path::Fixed(compiled, text.to_string()))
}

fn variable(policy: &str, reader: ElementReader<'_>) -> Result<JsonVariable, ConfigError> {
    let refuse = |name: &str, problem: &str| deploy_error(policy, name, problem);
    let name = reader.attr("name").map(str::trim).unwrap_or_default();
    if name.is_empty() {
        let problem = "a <Variable> in <JSONPayload> needs a `name` attribute";
        return Err(refuse("MissingName", problem));
    }
    let Some(json_path) = reader.child("JSONPath") else {
        let problem = format!("the <Variable> `{name}` in <JSONPayload> has no <JSONPath>");
        return Err(refuse("NoJSONPathsToEvaluate", &problem));
    };
    let text = json_path.element().text.as_str();
    if text.is_empty() {
        let problem = format!("the <JSONPath> of the <Variable> `{name}` is empty");
        return Err(refuse("EmptyJSONPathExpression", &problem));
    }
    let kind = reader.attr("type").unwrap_or("string");
    let unknown = || reader.error("Variable", &format!("has the unknown type `{kind}`"));
    Ok(JsonVariable {
        name: name.to_string(),
        kind: VarType::parse(kind).ok_or_else(unknown)?,
        path: path(policy, text)?,
    })
}

pub fn parse_all(
    reader: ElementReader<'_>,
    policy: &str,
) -> Result<Vec<JsonVariable>, ConfigError> {
    let Some(payload) = reader.child("JSONPayload") else {
        return Ok(Vec::new());
    };
    let variables: Vec<_> = payload.children("Variable").collect();
    if variables.is_empty() {
        let problem = "<JSONPayload> has no <Variable> with a <JSONPath>";
        return Err(deploy_error(policy, "NoJSONPathsToEvaluate", problem));
    }
    variables.into_iter().map(|v| variable(policy, v)).collect()
}

fn text_of(json: &Json) -> String {
    match json {
        Json::String(s) => s.clone(),
        other => other.to_string(),
    }
}

impl JsonVariable {
    /// The path for this request; `None` when a template resolved to
    /// nothing and unresolved variables are ignored.
    fn resolve(&self, vars: &dyn Variables, ignore: bool) -> Result<Option<JsonPath>, Failure> {
        let template = match &self.path {
            Path::Fixed(path, _) => return Ok(Some(path.clone())),
            Path::Template(template) => template,
        };
        let invalid = || Failure::new(INVALID_JSON_PATH, &[template.source()]);
        let text = render_checked(template, vars, ignore).map_err(|_| invalid())?;
        if text.trim().is_empty() && ignore {
            return Ok(None);
        }
        JsonPath::parse(text.trim())
            .map(Some)
            .map_err(|_| invalid())
    }

    fn source(&self) -> &str {
        match &self.path {
            Path::Fixed(_, text) => text,
            Path::Template(template) => template.source(),
        }
    }

    /// The value the path selects. A path that selects nothing is the
    /// fault `InvalidJSONPath`, or no variable when `ignore` is set.
    fn extract(
        &self,
        json: &Json,
        vars: &dyn Variables,
        ignore: bool,
    ) -> Result<Option<Value>, Failure> {
        let Some(path) = self.resolve(vars, ignore)? else {
            return Ok(None);
        };
        let nodes = path.query(json).all();
        let selected = match nodes.as_slice() {
            [] if ignore => return Ok(None),
            [] => return Err(Failure::new(INVALID_JSON_PATH, &[self.source()])),
            [one] => (*one).clone(),
            many => Json::Array(many.iter().map(|n| (*n).clone()).collect()),
        };
        self.kind.cast_text(&text_of(&selected)).map(Some)
    }
}

/// Evaluate every variable's path against the payload.
pub fn extract(
    variables: &[JsonVariable],
    text: &str,
    vars: &dyn Variables,
    ignore: bool,
) -> Result<Vec<(String, Value)>, Failure> {
    let failed = |reason: &str| Failure::new(EXECUTION_FAILED, &[reason]);
    if text.trim().is_empty() {
        return Err(failed("the JSON payload is empty"));
    }
    let json: Json = serde_json::from_str(text).map_err(|e| failed(&e.to_string()))?;
    let mut out = Vec::new();
    for variable in variables {
        if let Some(value) = variable.extract(&json, vars, ignore)? {
            out.push((variable.name.clone(), value));
        }
    }
    Ok(out)
}
