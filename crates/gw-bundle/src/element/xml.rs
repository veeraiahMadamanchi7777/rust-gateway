use super::raw::raw_content;
use super::{ElementError, ElementSource};
use gw_core::Element;
use roxmltree::Node;

/// Apigee's own format. Element and attribute names keep their prefix;
/// namespace declarations are dropped. An element whose content belongs
/// to the message keeps it as written (see [`super::raw`]).
pub struct XmlSource;

impl ElementSource for XmlSource {
    fn parse(&self, text: &str) -> Result<Element, ElementError> {
        let text = text.trim_start_matches('\u{feff}');
        let document = roxmltree::Document::parse(text).map_err(|e| ElementError(e.to_string()))?;
        Ok(element(document.root_element(), text))
    }

    fn render(&self, element: &Element) -> String {
        element.to_xml()
    }
}

fn element(node: Node, source: &str) -> Element {
    let mut text = String::new();
    let mut children = Vec::new();
    for child in node.children() {
        if child.is_element() {
            children.push(element(child, source));
        } else if child.is_text() {
            text.push_str(child.text().unwrap_or_default());
        }
    }
    let name = qualified_name(node);
    Element {
        raw: raw_content(&name, !children.is_empty(), &source[node.range()]),
        name,
        attrs: node
            .attributes()
            .map(|a| (a.name().to_string(), a.value().to_string()))
            .collect(),
        text: text.trim().to_string(),
        children,
    }
}

fn qualified_name(node: Node) -> String {
    let tag = node.tag_name();
    let prefix = tag.namespace().and_then(|ns| node.lookup_prefix(ns));
    match prefix {
        Some(prefix) if !prefix.is_empty() => format!("{prefix}:{}", tag.name()),
        _ => tag.name().to_string(),
    }
}
