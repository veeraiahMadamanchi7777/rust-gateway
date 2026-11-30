use crate::bundle::Document;
use std::fmt;

/// One problem found in a bundle.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    /// The id of the rule that found it.
    pub rule: &'static str,
    /// Path of the file, such as `apiproxy/proxies/default.xml`.
    pub file: String,
    /// Path of the element in the file, such as
    /// `ProxyEndpoint[default]/PreFlow[PreFlow]/Request/Step`.
    pub element: String,
    pub message: String,
}

impl Diagnostic {
    pub(crate) fn new(rule: &'static str, doc: &Document, element: &str, message: String) -> Self {
        Diagnostic {
            rule,
            file: doc.path.clone(),
            element: element.to_string(),
            message,
        }
    }
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let Diagnostic {
            rule,
            file,
            element,
            message,
        } = self;
        write!(f, "{file}: {element}: {message} [{rule}]")
    }
}
