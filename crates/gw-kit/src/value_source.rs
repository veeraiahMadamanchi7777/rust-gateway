use gw_core::{Element, Variables};

/// A value given as a variable reference, a literal, or both:
/// `<X ref="var">literal</X>` (also `<X value="literal"/>`). The variable
/// wins when it is set and not empty; the literal is the fallback.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ValueSource {
    reference: Option<String>,
    literal: Option<String>,
}

impl ValueSource {
    pub fn parse(element: &Element) -> Self {
        let text = Some(element.text.as_str()).filter(|t| !t.is_empty());
        ValueSource {
            reference: element.attr("ref").map(str::to_string),
            literal: text.or(element.attr("value")).map(str::to_string),
        }
    }

    pub fn literal(&self) -> Option<&str> {
        self.literal.as_deref()
    }

    pub fn has_reference(&self) -> bool {
        self.reference.is_some()
    }

    /// True when neither a reference nor a literal was given.
    pub fn is_empty(&self) -> bool {
        self.reference.is_none() && self.literal.is_none()
    }

    pub fn resolve(&self, vars: &dyn Variables) -> Option<String> {
        self.reference
            .as_ref()
            .and_then(|name| vars.get(name))
            .map(|value| value.to_string())
            .filter(|text| !text.is_empty())
            .or_else(|| self.literal.clone())
    }
}
