use gw_core::{ConfigError, Element};
use gw_expr::Template;

/// Reads typed configuration out of an element, with errors that name the
/// policy and the element at fault. Every policy parses its config with it.
#[derive(Clone, Copy)]
pub struct ElementReader<'a> {
    policy: &'a str,
    element: &'a Element,
}

impl<'a> ElementReader<'a> {
    pub fn new(policy: &'a str, element: &'a Element) -> Self {
        ElementReader { policy, element }
    }

    pub fn element(&self) -> &'a Element {
        self.element
    }

    pub fn attr(&self, name: &str) -> Option<&'a str> {
        self.element.attr(name)
    }

    pub fn child(&self, name: &str) -> Option<ElementReader<'a>> {
        self.element.child(name).map(|element| ElementReader {
            policy: self.policy,
            element,
        })
    }

    pub fn children(&self, name: &'a str) -> impl Iterator<Item = ElementReader<'a>> + 'a {
        let policy = self.policy;
        self.element
            .children_named(name)
            .map(move |element| ElementReader { policy, element })
    }

    /// The text of a child element, when the child exists and is not empty.
    pub fn text(&self, child: &str) -> Option<&'a str> {
        self.element.child_text(child)
    }

    pub fn required(&self, child: &str) -> Result<&'a str, ConfigError> {
        self.text(child)
            .ok_or_else(|| self.error(child, "is required"))
    }

    pub fn bool(&self, child: &str, default: bool) -> Result<bool, ConfigError> {
        match self.text(child).map(str::to_ascii_lowercase).as_deref() {
            None => Ok(default),
            Some("true") => Ok(true),
            Some("false") => Ok(false),
            Some(other) => {
                Err(self.error(child, &format!("must be true or false, found `{other}`")))
            }
        }
    }

    pub fn integer(&self, child: &str) -> Result<Option<i64>, ConfigError> {
        match self.text(child) {
            None => Ok(None),
            Some(text) => text
                .parse()
                .map(Some)
                .map_err(|_| self.error(child, &format!("must be a whole number, found `{text}`"))),
        }
    }

    /// A child's text parsed as a message template.
    pub fn template(&self, child: &str) -> Result<Option<Template>, ConfigError> {
        match self.text(child) {
            None => Ok(None),
            Some(text) => Template::parse(text)
                .map(Some)
                .map_err(|e| self.error(child, &e.message)),
        }
    }

    /// A config error about a child element of this one.
    pub fn error(&self, child: &str, problem: &str) -> ConfigError {
        ConfigError::new(
            self.policy,
            format!("<{child}> in <{}> {problem}", self.element.name),
        )
    }
}
