/// A generic configuration element. Both the XML and the YAML loaders produce
/// this tree, and the typed model and the policies are built from it.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct Element {
    pub name: String,
    pub attrs: Vec<(String, String)>,
    /// Trimmed text content.
    pub text: String,
    pub children: Vec<Element>,
    /// The inner content exactly as the file has it, kept by the loaders
    /// for elements whose content belongs to the message (a `<Payload>`
    /// holding XML): whitespace, the order of siblings, comments and CDATA
    /// are all as written, with only the space around the whole trimmed.
    /// It is XML source text, so `&amp;` is still `&amp;`. `None` when the
    /// loader keeps nothing beyond `text` and `children`.
    pub raw: Option<String>,
}

impl Element {
    pub fn new(name: impl Into<String>) -> Self {
        Element {
            name: name.into(),
            ..Default::default()
        }
    }

    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }

    pub fn child(&self, name: &str) -> Option<&Element> {
        self.children.iter().find(|c| c.name == name)
    }

    pub fn children_named<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Element> + 'a {
        self.children.iter().filter(move |c| c.name == name)
    }

    /// Text of a named child, if the child exists and has text.
    pub fn child_text(&self, name: &str) -> Option<&str> {
        self.child(name)
            .map(|c| c.text.as_str())
            .filter(|t| !t.is_empty())
    }

    /// A boolean attribute, with a default when absent.
    pub fn bool_attr(&self, name: &str, default: bool) -> bool {
        match self.attr(name) {
            Some(v) => v.trim().eq_ignore_ascii_case("true"),
            None => default,
        }
    }

    /// Serialize as indented XML.
    pub fn to_xml(&self) -> String {
        let mut out =
            String::from("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n");
        self.write_xml(&mut out, 0);
        out
    }

    fn write_xml(&self, out: &mut String, depth: usize) {
        let pad = "  ".repeat(depth);
        out.push_str(&pad);
        out.push('<');
        out.push_str(&self.name);
        for (k, v) in &self.attrs {
            out.push(' ');
            out.push_str(k);
            out.push_str("=\"");
            out.push_str(&escape(v, true));
            out.push('"');
        }
        if self.children.is_empty() && self.text.is_empty() {
            out.push_str("/>\n");
            return;
        }
        out.push('>');
        if let Some(raw) = &self.raw {
            out.push_str(raw);
        } else if self.children.is_empty() {
            out.push_str(&escape(&self.text, false));
        } else {
            out.push('\n');
            if !self.text.is_empty() {
                out.push_str(&pad);
                out.push_str("  ");
                out.push_str(&escape(&self.text, false));
                out.push('\n');
            }
            for c in &self.children {
                c.write_xml(out, depth + 1);
            }
            out.push_str(&pad);
        }
        out.push_str("</");
        out.push_str(&self.name);
        out.push_str(">\n");
    }
}

fn escape(s: &str, attr: bool) -> String {
    let mut o = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => o.push_str("&amp;"),
            '<' => o.push_str("&lt;"),
            '>' => o.push_str("&gt;"),
            '"' if attr => o.push_str("&quot;"),
            c => o.push(c),
        }
    }
    o
}
