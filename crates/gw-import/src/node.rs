//! A small builder for configuration elements, so neither jumps nor the
//! emitter write XML strings. A [`Node`] becomes a `gw_core::Element` and
//! is written with `Element::to_xml`.

use gw_core::Element;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Node {
    name: String,
    attrs: Vec<(String, String)>,
    text: String,
    children: Vec<Node>,
}

impl Node {
    pub fn new(name: impl Into<String>) -> Node {
        Node {
            name: name.into(),
            ..Node::default()
        }
    }

    /// A new child element, appended after the others.
    pub fn child(&mut self, name: impl Into<String>) -> &mut Node {
        self.children.push(Node::new(name));
        self.children.last_mut().expect("just pushed")
    }

    /// The element at `path` (`Remove/Headers/Header`): the parents are
    /// found or created, the last element is always new, so two calls
    /// with the same path give two `Header` elements under one `Headers`.
    pub fn path(&mut self, path: &str) -> &mut Node {
        let mut parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
        let last = parts.pop().expect("a path names at least one element");
        let mut at = self;
        for part in parts {
            at = at.find_or_add(part);
        }
        at.child(last)
    }

    fn find_or_add(&mut self, name: &str) -> &mut Node {
        match self.children.iter().position(|c| c.name == name) {
            Some(index) => &mut self.children[index],
            None => self.child(name),
        }
    }

    pub fn attr(&mut self, name: impl Into<String>, value: impl Into<String>) -> &mut Node {
        self.attrs.push((name.into(), value.into()));
        self
    }

    pub fn text(&mut self, text: impl Into<String>) -> &mut Node {
        self.text = text.into();
        self
    }

    /// Append a finished node.
    pub fn push(&mut self, node: Node) -> &mut Node {
        self.children.push(node);
        self
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    /// The value of an attribute, if set.
    pub fn attribute(&self, name: &str) -> Option<&str> {
        let found = self.attrs.iter().find(|(k, _)| k == name);
        found.map(|(_, v)| v.as_str())
    }

    pub fn into_element(self) -> Element {
        Element {
            name: self.name,
            attrs: self.attrs,
            text: self.text,
            children: self.children.into_iter().map(Node::into_element).collect(),
            raw: None,
        }
    }

    pub fn to_xml(&self) -> String {
        self.clone().into_element().to_xml()
    }
}

/// `<name>text</name>`.
pub fn leaf(name: &str, text: impl Into<String>) -> Node {
    let mut node = Node::new(name);
    node.text(text);
    node
}
