use super::options::{Content, Options};
use serde_json::{Map, Value as Json};

/// Convert a JSON document to XML text.
pub fn to_xml(json: &Json, options: &Options) -> String {
    let mut writer = Writer {
        options,
        out: String::new(),
        glued: false,
    };
    if !options.omit_declaration {
        writer
            .out
            .push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>");
        writer.newline();
    }
    match json {
        Json::Array(items) => writer.wrapped(&options.array_root, &options.array_item, items),
        Json::Object(map) => match single_entry(map) {
            Some((name, Json::Array(items))) => writer.wrapped(&options.array_root, name, items),
            Some((name, value)) => writer.element(name, value, 0),
            None => writer.element(&options.object_root, json, 0),
        },
        scalar => writer.element(&options.object_root, scalar, 0),
    }
    writer.out
}

fn single_entry(map: &Map<String, Json>) -> Option<(&String, &Json)> {
    (map.len() == 1).then(|| map.iter().next()).flatten()
}

struct Writer<'a> {
    options: &'a Options,
    out: String,
    /// Text was just written: what follows continues on the same line.
    glued: bool,
}

impl Writer<'_> {
    fn newline(&mut self) {
        if self.options.indent {
            self.out.push('\n');
        }
    }

    fn pad(&mut self, depth: usize) {
        if std::mem::take(&mut self.glued) {
            return;
        }
        if self.options.indent {
            self.out.push_str(&"  ".repeat(depth));
        }
    }

    /// A root element holding one `item` element per array entry.
    fn wrapped(&mut self, root: &str, item: &str, items: &[Json]) {
        self.out.push_str(&format!("<{root}>"));
        self.newline();
        for value in items {
            self.element(item, value, 1);
        }
        self.out.push_str(&format!("</{root}>"));
        self.newline();
    }

    fn element(&mut self, key: &str, value: &Json, depth: usize) {
        let name = self.name(key);
        match value {
            Json::Array(items) => items.iter().for_each(|i| self.element(key, i, depth)),
            Json::Object(map) => self.object(&name, map, depth),
            scalar => {
                self.pad(depth);
                let text = self.scalar(scalar);
                self.out.push_str(&format!("<{name}>{text}</{name}>"));
                self.newline();
            }
        }
    }

    fn object(&mut self, name: &str, map: &Map<String, Json>, depth: usize) {
        let parts = super::options::split(map, self.options);
        self.pad(depth);
        self.out.push_str(&format!("<{name}"));
        for (attr, value) in &parts.attributes {
            let value = escape(value, true);
            self.out.push_str(&format!(" {attr}=\"{value}\""));
        }
        self.out.push('>');
        let nested = parts
            .content
            .iter()
            .any(|c| matches!(c, Content::Child(..)));
        if nested {
            self.newline();
        }
        for item in &parts.content {
            match item {
                Content::Text(text) => self.text(text),
                Content::Child(key, value) => self.element(key, value, depth + 1),
            }
        }
        if nested {
            self.pad(depth);
        }
        self.glued = false;
        self.out.push_str(&format!("</{name}>"));
        self.newline();
    }

    /// Text among child elements stays on the line of the element before it.
    fn text(&mut self, text: &str) {
        if self.out.ends_with('\n') {
            self.out.pop();
        }
        self.out.push_str(&escape(text, false));
        self.glued = true;
    }

    fn scalar(&self, value: &Json) -> String {
        match value {
            Json::Null => String::new(),
            Json::String(s) if *s == self.options.null_value => String::new(),
            Json::String(s) => escape(s, false),
            other => other.to_string(),
        }
    }

    /// A JSON key as an XML name: the namespace separator becomes `:` and
    /// runs of characters XML does not allow are replaced.
    fn name(&self, key: &str) -> String {
        let separator = self.options.namespace_separator.as_deref();
        let key = match separator.filter(|s| !s.is_empty()) {
            Some(separator) => key.replace(separator, ":"),
            None => key.to_string(),
        };
        let Some(replacement) = &self.options.invalid_chars_replacement else {
            return key;
        };
        let (mut out, mut in_run) = (String::new(), false);
        for c in key.chars() {
            let valid = c.is_alphanumeric() || "_-.:".contains(c);
            if valid {
                out.push(c);
            } else if !in_run {
                out.push_str(replacement);
            }
            in_run = !valid;
        }
        out
    }
}

pub fn escape(text: &str, attribute: bool) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' if attribute => out.push_str("&quot;"),
            c => out.push(c),
        }
    }
    out
}
