use super::options::Options;
use roxmltree::Node;
use serde_json::{Map, Value as Json};

/// Convert XML text to JSON text, or say why the XML cannot be read.
pub fn to_json(xml: &str, options: &Options) -> Result<String, String> {
    if xml.trim().is_empty() {
        return Err("the XML payload is empty".to_string());
    }
    let doc = roxmltree::Document::parse(xml).map_err(|e| e.to_string())?;
    let root = doc.root_element();
    let name = key(root, options);
    let mut map = Map::new();
    map.insert(name.clone(), element(root, &name, options));
    let mut json = Json::Object(map);
    for _ in 0..options.strip_levels {
        json = match json {
            Json::Object(map) if map.len() == 1 && map.values().all(Json::is_object) => map
                .into_iter()
                .next()
                .map(|(_, inner)| inner)
                .unwrap_or_default(),
            other => other,
        };
    }
    Ok(format!(
        "{}{json}{}",
        options.output_prefix, options.output_suffix
    ))
}

/// The JSON key of an element: its local name, with the namespace prefix
/// when namespaces are kept.
fn key(node: Node, options: &Options) -> String {
    let local = node.tag_name().name();
    let prefix = node
        .tag_name()
        .namespace()
        .and_then(|uri| node.lookup_prefix(uri))
        .filter(|p| !p.is_empty());
    match (prefix, &options.namespace_separator) {
        (Some(prefix), Some(separator)) => format!("{prefix}{separator}{local}"),
        _ => local.to_string(),
    }
}

fn element(node: Node, path: &str, options: &Options) -> Json {
    let mut map = Map::new();
    properties(node, options, &mut map);
    let mut groups: Vec<(String, Vec<Json>)> = Vec::new();
    for child in node.children().filter(Node::is_element) {
        let name = key(child, options);
        let value = element(child, &format!("{path}/{name}"), options);
        match groups.iter_mut().find(|(n, _)| *n == name) {
            Some((_, values)) => values.push(value),
            None => groups.push((name, vec![value])),
        }
    }
    let text = text_of(node, !groups.is_empty());
    let text = text.as_str();
    let as_value = text.is_empty() || !options.text_always_as_property;
    if map.is_empty() && groups.is_empty() && as_value {
        return leaf(text, options);
    }
    if !text.is_empty() {
        map.insert(options.text_node.clone(), scalar(text, options));
    }
    for (name, mut values) in groups {
        let rule = options
            .arrays
            .iter()
            .find(|(p, _)| *p == format!("{path}/{name}"));
        let value = match (values.len(), rule) {
            (1, None) => values.remove(0),
            _ => Json::Array(values),
        };
        if rule.is_some_and(|(_, unwrap)| *unwrap) {
            return value;
        }
        map.insert(name, value);
    }
    Json::Object(map)
}

/// The text of an element. Text that is the only content is trimmed. Text
/// beside child elements keeps its line breaks: the indentation before the
/// next tag is dropped, and so is text that is only whitespace.
fn text_of(node: Node, mixed: bool) -> String {
    let texts = node.children().filter(Node::is_text);
    let texts = texts.filter_map(|c| c.text());
    if !mixed {
        return texts.collect::<String>().trim().to_string();
    }
    texts
        .filter(|text| !text.trim().is_empty())
        .map(|text| text.trim_end_matches([' ', '\t']))
        .collect()
}

/// Namespace declarations and attributes, as the options place them.
fn properties(node: Node, options: &Options, map: &mut Map<String, Json>) {
    let declared: Vec<_> = node.namespaces().collect();
    let inherited = node.parent_element().map_or(0, |p| p.namespaces().count());
    if let (Some(block), true) = (&options.namespace_block, declared.len() > inherited) {
        let default = options.default_namespace_node.clone().unwrap_or_default();
        let mut namespaces = Map::new();
        for ns in &declared[..declared.len() - inherited] {
            let name = ns.name().map_or(default.clone(), str::to_string);
            namespaces.insert(name, Json::from(ns.uri()));
        }
        map.insert(block.clone(), Json::Object(namespaces));
    }
    let mut attributes = Map::new();
    for attribute in node.attributes() {
        let name = format!("{}{}", options.attribute_prefix, attribute.name());
        attributes.insert(name, Json::from(attribute.value()));
    }
    match &options.attribute_block {
        Some(block) if !attributes.is_empty() => {
            map.insert(block.clone(), Json::Object(attributes));
        }
        _ => map.extend(attributes),
    }
}

/// An element with nothing but text.
fn leaf(text: &str, options: &Options) -> Json {
    match (text.is_empty(), options.recognize_null, &options.null_value) {
        (false, _, _) => scalar(text, options),
        (true, true, Some(value)) => Json::from(value.as_str()),
        (true, true, None) => Json::Null,
        (true, false, _) => Json::Object(Map::new()),
    }
}

fn scalar(text: &str, options: &Options) -> Json {
    let number = || serde_json::from_str::<serde_json::Number>(text).ok();
    match text {
        "true" | "false" if options.recognize_boolean => Json::Bool(text == "true"),
        _ if options.recognize_number => number().map_or(Json::from(text), Json::Number),
        _ => Json::from(text),
    }
}
