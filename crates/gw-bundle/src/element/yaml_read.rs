use super::raw::parse_fragment;
use super::yaml::{is_attribute_key, ATTRS_KEY, RAW_KEY, TEXT_KEY};
use super::ElementError;
use gw_core::Element;
use serde_yaml_ng::Value;

type Res<T> = Result<T, ElementError>;

pub fn parse(text: &str) -> Res<Element> {
    let value: Value = serde_yaml_ng::from_str(text).map_err(|e| ElementError(e.to_string()))?;
    let root = "a configuration file must be a map with one key, the root element name";
    let Value::Mapping(map) = value else {
        return Err(ElementError(root.to_string()));
    };
    let mut entries = map.iter();
    match (entries.next(), entries.next()) {
        (Some((key, body)), None) => element(key_text(key)?, body),
        _ => Err(ElementError(root.to_string())),
    }
}

fn element(name: String, body: &Value) -> Res<Element> {
    let mut el = Element::new(name);
    match body {
        Value::Null => {}
        Value::Mapping(map) => {
            for (key, value) in map {
                apply_key(&mut el, key_text(key)?, value)?;
            }
        }
        Value::Sequence(_) => return Err(problem(&el.name, "a list cannot hold a list")),
        Value::Tagged(_) => return Err(problem(&el.name, "YAML tags are not supported")),
        scalar => el.text = scalar_text(&el.name, scalar)?.trim().to_string(),
    }
    Ok(el)
}

fn apply_key(el: &mut Element, key: String, value: &Value) -> Res<()> {
    if key == TEXT_KEY {
        el.text = scalar_text(&key, value)?.trim().to_string();
    } else if key == RAW_KEY {
        raw_content(el, value)?;
    } else if key == ATTRS_KEY {
        extra_attributes(el, value)?;
    } else if is_attribute_key(&key) && is_scalar(value) {
        let text = scalar_text(&key, value)?;
        el.attrs.push((key, text));
    } else if let Value::Sequence(items) = value {
        for item in items {
            el.children.push(element(key.clone(), item)?);
        }
    } else {
        el.children.push(element(key, value)?);
    }
    Ok(())
}

/// `_raw`: the element's text and children are read from the content.
fn raw_content(el: &mut Element, value: &Value) -> Res<()> {
    let raw = scalar_text(RAW_KEY, value)?.trim().to_string();
    let content = parse_fragment(&raw)
        .map_err(|e| problem(RAW_KEY, &format!("must be well-formed XML content: {e}")))?;
    el.text = content.text;
    el.children = content.children;
    el.raw = Some(raw);
    Ok(())
}

fn extra_attributes(el: &mut Element, value: &Value) -> Res<()> {
    let Value::Mapping(map) = value else {
        return Err(problem(
            ATTRS_KEY,
            "must be a map of attribute names to values",
        ));
    };
    for (key, value) in map {
        let name = key_text(key)?;
        let text = scalar_text(&name, value)?;
        el.attrs.push((name, text));
    }
    Ok(())
}

fn is_scalar(value: &Value) -> bool {
    matches!(value, Value::Bool(_) | Value::Number(_) | Value::String(_))
}

fn scalar_text(owner: &str, value: &Value) -> Res<String> {
    match value {
        Value::String(text) => Ok(text.clone()),
        Value::Bool(flag) => Ok(flag.to_string()),
        Value::Number(number) => Ok(number.to_string()),
        Value::Null => Ok(String::new()),
        _ => Err(problem(owner, "must be a plain value")),
    }
}

fn key_text(key: &Value) -> Res<String> {
    match key {
        Value::String(text) => Ok(text.clone()),
        other => Err(ElementError(format!(
            "keys must be strings, found `{}`",
            serde_yaml_ng::to_string(other).unwrap_or_default().trim()
        ))),
    }
}

fn problem(owner: &str, message: &str) -> ElementError {
    ElementError(format!("`{owner}`: {message}"))
}
