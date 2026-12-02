//! An AWS file as JSON values: an export, AWS CLI output, or a
//! CloudFormation or SAM template. A template's short-form tags
//! (`!Sub x`, `!GetAtt a.b`, `!If [..]`) become the long forms
//! (`{"Fn::Sub": x}`, `{"Fn::GetAtt": ["a", "b"]}`), which a template may
//! also use, so that the rest of the kit sees one form. Keys that are not
//! strings (`200:` for a response) become strings.

use serde_json::{Map, Number, Value};
use serde_yaml_ng::Value as Yaml;

/// The long form of a short-form tag: `!Ref` and `!Condition` keep their
/// name, every other tag is a function, `Fn::<name>`.
fn long_form(tag: &str, value: Value) -> Value {
    let name = tag.trim_start_matches('!');
    let key = match name {
        "Ref" | "Condition" => name.to_string(),
        _ => format!("Fn::{name}"),
    };
    let value = match (name, value) {
        ("GetAtt", Value::String(text)) => match text.split_once('.') {
            Some((resource, attribute)) => Value::from(vec![resource, attribute]),
            None => Value::String(text),
        },
        (_, value) => value,
    };
    let mut map = Map::new();
    map.insert(key, value);
    Value::Object(map)
}

fn key(yaml: &Yaml) -> String {
    match yaml {
        Yaml::String(text) => text.clone(),
        Yaml::Number(n) => n.to_string(),
        Yaml::Bool(b) => b.to_string(),
        Yaml::Null => "null".into(),
        other => serde_yaml_ng::to_string(other).unwrap_or_default(),
    }
}

fn number(n: &serde_yaml_ng::Number) -> Value {
    if let Some(i) = n.as_i64() {
        return Value::from(i);
    }
    if let Some(u) = n.as_u64() {
        return Value::from(u);
    }
    let float = n.as_f64().and_then(Number::from_f64);
    float.map_or(Value::Null, Value::Number)
}

fn json(yaml: Yaml) -> Value {
    match yaml {
        Yaml::Null => Value::Null,
        Yaml::Bool(b) => Value::Bool(b),
        Yaml::Number(n) => number(&n),
        Yaml::String(text) => Value::String(text),
        Yaml::Sequence(items) => Value::Array(items.into_iter().map(json).collect()),
        Yaml::Mapping(map) => {
            let pairs = map.into_iter().map(|(k, v)| (key(&k), json(v)));
            Value::Object(pairs.collect())
        }
        Yaml::Tagged(tagged) => {
            let tag = tagged.tag.to_string();
            long_form(&tag, json(tagged.value))
        }
    }
}

/// Parse a YAML or JSON file of an AWS import.
pub fn parse(text: &str) -> Result<Value, String> {
    let yaml: Yaml = serde_yaml_ng::from_str(text)
        .map_err(|e| format!("the export is not YAML or JSON: {e}"))?;
    Ok(json(yaml))
}
