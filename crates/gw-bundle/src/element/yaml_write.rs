use super::yaml::{is_attribute_key, ATTRS_KEY, RAW_KEY, TEXT_KEY};
use gw_core::Element;
use serde_yaml_ng::{Mapping, Value};

pub fn render(element: &Element) -> String {
    let mut root = Mapping::new();
    root.insert(Value::String(element.name.clone()), body(element));
    serde_yaml_ng::to_string(&Value::Mapping(root)).expect("a tree of plain values serializes")
}

fn body(el: &Element) -> Value {
    if let Some(raw) = &el.raw {
        let mut map = Mapping::new();
        write_attributes(el, &mut map);
        map.insert(RAW_KEY.into(), Value::String(raw.clone()));
        return Value::Mapping(map);
    }
    if el.attrs.is_empty() && el.children.is_empty() {
        return match el.text.as_str() {
            "" => Value::Null,
            text => scalar(text),
        };
    }
    let mut map = Mapping::new();
    write_attributes(el, &mut map);
    if !el.text.is_empty() {
        map.insert(TEXT_KEY.into(), scalar(&el.text));
    }
    for name in child_names(el) {
        map.insert(name.into(), children(el, name));
    }
    Value::Mapping(map)
}

/// Attributes as plain keys; the ones that would not read back as
/// attributes go under `_attrs`.
fn write_attributes(el: &Element, map: &mut Mapping) {
    let mut extra = Mapping::new();
    for (name, value) in &el.attrs {
        if is_attribute_key(name) {
            map.insert(name.as_str().into(), scalar(value));
        } else {
            extra.insert(name.as_str().into(), scalar(value));
        }
    }
    if !extra.is_empty() {
        map.insert(ATTRS_KEY.into(), Value::Mapping(extra));
    }
}

/// Child element names, each once, in order of first appearance.
fn child_names(el: &Element) -> Vec<&str> {
    let mut names: Vec<&str> = Vec::new();
    for child in &el.children {
        if !names.contains(&child.name.as_str()) {
            names.push(&child.name);
        }
    }
    names
}

fn children(el: &Element, name: &str) -> Value {
    let mut bodies: Vec<Value> = el.children_named(name).map(body).collect();
    if bodies.len() > 1 {
        return Value::Sequence(bodies);
    }
    let only = bodies.remove(0);
    let reads_as_attribute =
        is_attribute_key(name) && !matches!(only, Value::Null | Value::Mapping(_));
    if reads_as_attribute {
        let mut wrapped = Mapping::new();
        wrapped.insert(TEXT_KEY.into(), only);
        return Value::Mapping(wrapped);
    }
    only
}

/// `true`, `false` and whole numbers are written bare when reading them
/// back gives the same text; everything else is a string.
fn scalar(text: &str) -> Value {
    match text {
        "true" => return Value::Bool(true),
        "false" => return Value::Bool(false),
        _ => {}
    }
    match text.parse::<i64>() {
        Ok(number) if number.to_string() == text => Value::Number(number.into()),
        _ => Value::String(text.to_string()),
    }
}
