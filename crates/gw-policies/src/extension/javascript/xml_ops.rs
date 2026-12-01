//! The native side of `content.asXML`: the document without its comments,
//! and its elements as a tree a script can walk by name.

use serde_json::{json, Value as Json};

/// The text without `<!-- ... -->` comments.
fn without_comments(text: &str) -> String {
    let mut cleaned = String::new();
    let mut rest = text;
    while let Some(start) = rest.find("<!--") {
        cleaned.push_str(&rest[..start]);
        rest = match rest[start..].find("-->") {
            Some(end) => &rest[start + end + 3..],
            None => "",
        };
    }
    cleaned.push_str(rest);
    cleaned.trim_end().to_string()
}

/// `n` the local name, `a` the attributes, `c` the child elements and `t`
/// the text inside.
fn node(element: roxmltree::Node) -> Json {
    let attributes: serde_json::Map<String, Json> = element
        .attributes()
        .map(|a| (a.name().to_string(), Json::from(a.value())))
        .collect();
    let children: Vec<Json> = element
        .children()
        .filter(|c| c.is_element())
        .map(node)
        .collect();
    let texts = element.descendants().filter(|d| d.is_text());
    let text: String = texts.filter_map(|d| d.text()).collect();
    json!({"n": element.tag_name().name(), "a": attributes, "c": children, "t": text.trim()})
}

/// `{cleaned, root}`; `root` is absent when the text is not XML.
pub fn view(text: &str) -> Json {
    let root = roxmltree::Document::parse(text).ok();
    let root = root.map(|document| node(document.root_element()));
    json!({"cleaned": without_comments(text), "root": root})
}
