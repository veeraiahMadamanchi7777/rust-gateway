use crate::ElementReader;
use gw_core::{ConfigError, Element, Variables};
use std::str::FromStr;

/// The `<X ref="variable">default</X>` idiom: a value taken from a flow
/// variable when it is set, otherwise from the element's literal text
/// (or its `value` attribute, as in `<Parameter value="..."/>`). A
/// variable that is unset, null or empty counts as not set.
#[derive(Debug, Clone, PartialEq)]
pub struct RefOrValue<T = String> {
    reference: Option<String>,
    literal: Option<T>,
}

impl<T: FromStr + Clone> RefOrValue<T> {
    pub fn new(reference: Option<&str>, literal: Option<T>) -> Self {
        RefOrValue {
            reference: reference.filter(|r| !r.is_empty()).map(str::to_string),
            literal,
        }
    }

    pub fn literal(value: T) -> Self {
        RefOrValue {
            reference: None,
            literal: Some(value),
        }
    }

    pub fn variable(name: &str) -> Self {
        RefOrValue {
            reference: Some(name.to_string()),
            literal: None,
        }
    }

    /// Read a child element with a `ref` attribute and/or literal text.
    pub fn read(parent: &ElementReader, child: &str) -> Result<Option<Self>, ConfigError> {
        Self::read_with(parent, child, "ref")
    }

    /// As [`read`](Self::read), for elements whose reference attribute has
    /// another name, such as `countRef` on Quota's `<Allow>`.
    pub fn read_with(
        parent: &ElementReader,
        child: &str,
        attr: &str,
    ) -> Result<Option<Self>, ConfigError> {
        let Some(element) = parent.child(child) else {
            return Ok(None);
        };
        let reference = element.attr(attr).filter(|r| !r.is_empty());
        let text = element.element().text.as_str();
        let literal = match text {
            "" => None,
            text => Some(
                text.parse::<T>()
                    .map_err(|_| parent.error(child, &format!("has an invalid value `{text}`")))?,
            ),
        };
        Ok(Some(RefOrValue {
            reference: reference.map(str::to_string),
            literal,
        }))
    }

    /// The literal fallback, if one was given.
    pub fn literal_value(&self) -> Option<&T> {
        self.literal.as_ref()
    }

    pub fn has_reference(&self) -> bool {
        self.reference.is_some()
    }

    /// True when neither a reference nor a literal was given.
    pub fn is_empty(&self) -> bool {
        self.reference.is_none() && self.literal.is_none()
    }

    /// The name of the referenced variable, for fault messages.
    pub fn reference(&self) -> Option<&str> {
        self.reference.as_deref()
    }

    /// The variable's value when set and valid, otherwise the literal.
    pub fn resolve(&self, vars: &dyn Variables) -> Option<T> {
        self.variable_value(vars)
            .and_then(Result::ok)
            .or_else(|| self.literal.clone())
    }

    /// As [`resolve`](Self::resolve), but a variable that is set to
    /// something unparseable is an error carrying the offending text.
    pub fn resolve_strict(&self, vars: &dyn Variables) -> Result<Option<T>, String> {
        match self.variable_value(vars) {
            Some(Ok(value)) => Ok(Some(value)),
            Some(Err(text)) => Err(text),
            None => Ok(self.literal.clone()),
        }
    }

    fn variable_value(&self, vars: &dyn Variables) -> Option<Result<T, String>> {
        let value = vars.get(self.reference.as_deref()?)?;
        let text = value.to_string();
        if value.is_null() || text.is_empty() {
            return None;
        }
        let parsed = text.parse::<T>().or_else(|_| text.trim().parse::<T>());
        Some(parsed.map_err(|_| text))
    }
}

impl RefOrValue<String> {
    /// Read text values from an element: `ref` names the variable, the
    /// text (or the `value` attribute) is the literal.
    pub fn parse(element: &Element) -> Self {
        let text = Some(element.text.as_str()).filter(|t| !t.is_empty());
        let literal = text.or(element.attr("value")).map(str::to_string);
        RefOrValue::new(element.attr("ref"), literal)
    }
}
