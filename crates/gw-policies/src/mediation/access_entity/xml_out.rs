//! Small XML writers for entity profiles.

pub fn wrap(tag: &str, text: &str) -> String {
    let mut out = String::new();
    leaf(&mut out, tag, text);
    out
}

pub fn leaf(out: &mut String, tag: &str, text: &str) {
    match text {
        "" => out.push_str(&format!("<{tag}/>")),
        text => out.push_str(&format!("<{tag}>{}</{tag}>", escape(text))),
    }
}

/// `<Tag>` around already rendered children, or `<Tag/>` without any.
pub fn group(out: &mut String, tag: &str, children: Vec<String>) {
    match children.is_empty() {
        true => out.push_str(&format!("<{tag}/>")),
        false => out.push_str(&format!("<{tag}>{}</{tag}>", children.concat())),
    }
}

pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
