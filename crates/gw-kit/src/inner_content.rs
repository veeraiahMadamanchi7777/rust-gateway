use gw_core::Element;

/// The content of an element as it was written: its text, or, when it
/// holds child elements (an XML payload), those children as compact XML.
pub fn inner_content(element: &Element) -> String {
    let mut out = String::new();
    if !element.children.is_empty() {
        out.push_str(&escape(&element.text, false));
        for child in &element.children {
            write(child, &mut out);
        }
        return out;
    }
    element.text.clone()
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
