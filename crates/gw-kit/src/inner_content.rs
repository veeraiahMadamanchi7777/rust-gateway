use gw_core::Element;

/// The content of an element as it was written. For an element the loader
/// kept raw (`Element::raw`, a `<Payload>` holding XML) that is the inner
/// text of the file: elements, comments and CDATA inside them exactly as
/// they stand, text outside any element with its entities decoded. Without
/// raw content it is the element's text, or, for a tree that was built
/// rather than loaded from XML, its children written as compact XML.
pub fn inner_content(element: &Element) -> String {
    match &element.raw {
        Some(raw) => as_written(raw).unwrap_or_else(|| raw.clone()),
        None if element.children.is_empty() => element.text.clone(),
        None => rebuilt(element),
    }
}

/// Raw content with the text between the top-level elements decoded.
fn as_written(raw: &str) -> Option<String> {
    let wrapped = format!("<Raw>{raw}</Raw>");
    let document = roxmltree::Document::parse(&wrapped).ok()?;
    let mut out = String::new();
    for node in document.root_element().children() {
        match node.text().filter(|_| node.is_text()) {
            Some(text) => out.push_str(text),
            None => out.push_str(&wrapped[node.range()]),
        }
    }
    Some(out)
}

fn rebuilt(element: &Element) -> String {
    let mut out = escape(&element.text, false);
    for child in &element.children {
        write(child, &mut out);
    }
    out
}

fn write(element: &Element, out: &mut String) {
    out.push('<');
    out.push_str(&element.name);
    for (name, value) in &element.attrs {
        out.push_str(&format!(" {name}=\"{}\"", escape(value, true)));
    }
    if element.children.is_empty() && element.text.is_empty() {
        out.push_str("/>");
        return;
    }
    out.push('>');
    out.push_str(&escape(&element.text, false));
    for child in &element.children {
        write(child, out);
    }
    out.push_str(&format!("</{}>", element.name));
}

fn escape(text: &str, attr: bool) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' if attr => out.push_str("&quot;"),
            c => out.push(c),
        }
    }
    out
}
