use super::{yaml_read, yaml_write, ElementError, ElementSource};
use gw_core::Element;

/// The YAML twin of the XML format, a one-to-one mapping:
///
/// - a file is a single-key map `{RootElementName: body}`;
/// - a key that starts with a lowercase letter and has a scalar value is
///   an attribute (the element `logLevel` is the one exception);
/// - `_text` is the text of an element that also has attributes or children;
/// - a list is a repeated child element, `null` an empty element;
/// - `_attrs` holds attributes the rule above cannot express, such as
///   capitalised ones inside an XML payload.
///
/// Repeated children are grouped where the first one stands, so the order
/// of *differently named* siblings interleaved with them is not kept.
pub struct YamlSource;

/// Key of an element's own text.
pub(super) const TEXT_KEY: &str = "_text";
/// Key of the map of attributes that cannot be written as plain keys.
pub(super) const ATTRS_KEY: &str = "_attrs";
/// Key of an element's inner content kept as XML source text.
pub(super) const RAW_KEY: &str = "_raw";
/// Elements whose names start lowercase yet are written as plain scalars.
const LOWERCASE_ELEMENTS: [&str; 1] = ["logLevel"];

/// Whether a key with a scalar value reads as an attribute.
pub(super) fn is_attribute_key(key: &str) -> bool {
    key.starts_with(|c: char| c.is_ascii_lowercase()) && !LOWERCASE_ELEMENTS.contains(&key)
}

impl ElementSource for YamlSource {
    fn parse(&self, text: &str) -> Result<Element, ElementError> {
        yaml_read::parse(text)
    }

    fn render(&self, element: &Element) -> String {
        yaml_write::render(element)
    }
}
