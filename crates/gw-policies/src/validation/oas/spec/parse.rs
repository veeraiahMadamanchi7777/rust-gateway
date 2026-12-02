//! Reading an OpenAPI document, JSON or YAML, into one JSON tree. YAML map
//! keys that are not strings (`200:` under `responses`) become strings.

use serde_json::{Map, Number, Value};
use serde_yaml_ng::Value as Yaml;

/// Parse the document; `json` when the file name ends in `.json`.
pub fn document(bytes: &[u8], json: bool) -> Result<Value, String> {
    if json {
        return serde_json::from_slice(bytes).map_err(|e| e.to_string());
    }
    let mut yaml: Yaml = serde_yaml_ng::from_slice(bytes).map_err(|e| e.to_string())?;
    yaml.apply_merge().map_err(|e| e.to_string())?;
    to_json(yaml)
}

fn to_json(yaml: Yaml) -> Result<Value, String> {
    Ok(match yaml {
        Yaml::Null => Value::Null,
        Yaml::Bool(b) => Value::Bool(b),
        Yaml::Number(n) => number(&n)?,
        Yaml::String(s) => Value::String(s),
        Yaml::Sequence(items) => {
            Value::Array(items.into_iter().map(to_json).collect::<Result<_, _>>()?)
        }
        Yaml::Mapping(map) => {
            let mut object = Map::new();
            for (key, value) in map {
                object.insert(key_text(key)?, to_json(value)?);
            }
            Value::Object(object)
        }
        Yaml::Tagged(tagged) => to_json(tagged.value)?,
    })
}

fn number(n: &serde_yaml_ng::Number) -> Result<Value, String> {
    let json = if let Some(i) = n.as_i64() {
        Number::from(i)
    } else if let Some(u) = n.as_u64() {
        Number::from(u)
    } else {
        let f = n.as_f64().unwrap_or(f64::NAN);
        Number::from_f64(f).ok_or_else(|| format!("the number {n} is not finite"))?
    };
    Ok(Value::Number(json))
}

fn key_text(key: Yaml) -> Result<String, String> {
    match key {
        Yaml::String(s) => Ok(s),
        Yaml::Number(n) => Ok(n.to_string()),
        Yaml::Bool(b) => Ok(b.to_string()),
        Yaml::Null => Ok("null".to_string()),
        other => Err(format!("a map key must be a string, found {other:?}")),
    }
}
