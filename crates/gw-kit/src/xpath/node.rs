//! A node an XPath expression can select: a node of the document tree or
//! an attribute of an element.

use roxmltree::Node;

#[derive(Debug, Clone, Copy)]
pub enum XNode<'a, 'i> {
    Tree(Node<'a, 'i>),
    /// An element and the index of one of its attributes.
    Attr(Node<'a, 'i>, usize),
}

impl<'a, 'i> XNode<'a, 'i> {
    /// The tree node: the node itself, or the element owning the attribute.
    pub fn tree(&self) -> Node<'a, 'i> {
        match self {
            XNode::Tree(node) | XNode::Attr(node, _) => *node,
        }
    }

    fn attribute(&self) -> Option<roxmltree::Attribute<'a, 'i>> {
        match self {
            XNode::Attr(owner, index) => owner.attributes().nth(*index),
            XNode::Tree(_) => None,
        }
    }

    /// A key that sorts nodes into document order.
    pub fn order(&self) -> (usize, usize) {
        match self {
            XNode::Tree(node) => (node.id().get_usize(), 0),
            XNode::Attr(owner, index) => (owner.id().get_usize(), index + 1),
        }
    }

    /// The XPath string-value: the text inside an element, the value of
    /// an attribute, the content of a text node or comment.
    pub fn string_value(&self) -> String {
        if let Some(attribute) = self.attribute() {
            return attribute.value().to_string();
        }
        let node = self.tree();
        if node.is_element() || node.is_root() {
            let texts = node.descendants().filter(Node::is_text);
            return texts.filter_map(|text| text.text()).collect();
        }
        match node.pi() {
            Some(pi) => pi.value.unwrap_or_default().to_string(),
            None => node.text().unwrap_or_default().to_string(),
        }
    }

    pub fn local_name(&self) -> &'a str {
        match self.attribute() {
            Some(attribute) => attribute.name(),
            None => self.tree().tag_name().name(),
        }
    }

    pub fn namespace(&self) -> Option<&'a str> {
        match self.attribute() {
            Some(attribute) => attribute.namespace(),
            None => self.tree().tag_name().namespace(),
        }
    }

    /// The name with its prefix, as `name()` gives it.
    pub fn qualified_name(&self) -> String {
        let prefix = self
            .namespace()
            .and_then(|uri| self.tree().lookup_prefix(uri))
            .filter(|prefix| !prefix.is_empty());
        match prefix {
            Some(prefix) => format!("{prefix}:{}", self.local_name()),
            None => self.local_name().to_string(),
        }
    }

    /// The node as XML: an element, comment or processing instruction as
    /// the document has it, text escaped, an attribute as its value.
    pub fn xml(&self) -> String {
        let node = self.tree();
        if self.attribute().is_some() {
            return self.string_value();
        }
        if node.is_text() {
            let text = self.string_value();
            return text.replace('&', "&amp;").replace('<', "&lt;");
        }
        let source = node.document().input_text();
        match node.is_root() {
            true => source[node.document().root_element().range()].to_string(),
            false => source[node.range()].to_string(),
        }
    }
}
