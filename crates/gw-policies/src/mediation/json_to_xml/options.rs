use gw_core::ConfigError;
use gw_kit::ElementReader;

/// The `<Options>` of JSONToXML, with Apigee's defaults.
pub struct Options {
    pub omit_declaration: bool,
    pub indent: bool,
    pub object_root: String,
    pub array_root: String,
    pub array_item: String,
    pub attribute_block: Option<String>,
    pub attribute_prefix: Option<String>,
    pub namespace_block: Option<String>,
    pub default_namespace_node: Option<String>,
    pub namespace_separator: Option<String>,
    pub text_node: Option<String>,
    pub null_value: String,
    pub invalid_chars_replacement: Option<String>,
}

impl Options {
    pub fn parse(policy: ElementReader<'_>) -> Result<Self, ConfigError> {
        let options = policy.child("Options");
        let text = |name: &str| options.and_then(|o| o.text(name)).map(str::to_string);
        let flag = |name: &str| options.map_or(Ok(false), |o| o.bool(name, false));
        let or = |name: &str, default: &str| text(name).unwrap_or_else(|| default.to_string());
        Ok(Options {
            omit_declaration: flag("OmitXmlDeclaration")?,
            indent: flag("Indent")?,
            object_root: or("ObjectRootElementName", "Root"),
            array_root: or("ArrayRootElementName", "Array"),
            array_item: or("ArrayItemElementName", "Item"),
            attribute_block: text("AttributeBlockName"),
            attribute_prefix: text("AttributePrefix"),
            namespace_block: text("NamespaceBlockName"),
            default_namespace_node: text("DefaultNamespaceNodeName"),
            namespace_separator: text("NamespaceSeparator"),
            text_node: text("TextNodeName"),
            null_value: or("NullValue", "NULL"),
            invalid_chars_replacement: text("InvalidCharsReplacement"),
        })
    }
}

/// The members of a JSON object, sorted into what they become in XML.
#[derive(Default)]
pub struct Parts<'a> {
    pub attributes: Vec<(String, String)>,
    /// Text and child elements, in the order of the JSON.
    pub content: Vec<Content<'a>>,
}

pub enum Content<'a> {
    Text(String),
    Child(&'a String, &'a serde_json::Value),
}

fn plain(value: &serde_json::Value) -> String {
    match value {
        serde_json::Value::String(s) => s.clone(),
        other => other.to_string(),
    }
}

/// Sort an object's members into attributes, namespace declarations
/// (which are attributes too), text and child elements.
pub fn split<'a>(map: &'a serde_json::Map<String, serde_json::Value>, o: &Options) -> Parts<'a> {
    let mut parts = Parts::default();
    for (key, value) in map {
        let block = value.as_object();
        let prefixed = o.attribute_prefix.as_deref().filter(|p| !p.is_empty());
        if let (true, Some(block)) = (o.attribute_block.as_ref() == Some(key), block) {
            let attrs = block.iter().map(|(k, v)| (k.clone(), plain(v)));
            parts.attributes.extend(attrs);
        } else if let (true, Some(block)) = (o.namespace_block.as_ref() == Some(key), block) {
            for (prefix, uri) in block {
                let name = if o.default_namespace_node.as_ref() == Some(prefix) {
                    "xmlns".to_string()
                } else {
                    format!("xmlns:{prefix}")
                };
                parts.attributes.push((name, plain(uri)));
            }
        } else if let Some(name) = prefixed.and_then(|p| key.strip_prefix(p)) {
            parts.attributes.push((name.to_string(), plain(value)));
        } else if o.text_node.as_ref() == Some(key) {
            parts.content.push(Content::Text(plain(value)));
        } else {
            parts.content.push(Content::Child(key, value));
        }
    }
    parts
}
