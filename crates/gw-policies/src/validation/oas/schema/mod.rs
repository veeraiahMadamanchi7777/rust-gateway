//! A validator for the OpenAPI 3.0 Schema Object, written for the keywords
//! Apigee's page lists as supported ("Supported OpenAPI Specifications
//! features", Schema object). References are followed within the document
//! only; nothing is fetched.

mod arrays;
mod combinators;
mod formats;
mod objects;
mod scalars;
mod strings;

use super::spec::Spec;
use serde_json::Value;

/// The deepest a schema may nest within one value, so a self-referencing
/// schema cannot recurse without end.
const MAX_DEPTH: usize = 64;

pub struct Validator<'a> {
    spec: &'a Spec,
}

/// Where in the message a value is, for the reason of a failure.
#[derive(Clone)]
pub struct At<'a> {
    pub path: String,
    depth: usize,
    validator: &'a Validator<'a>,
}

impl<'a> Validator<'a> {
    pub fn new(spec: &'a Spec) -> Self {
        Validator { spec }
    }

    /// Validate `value` against `schema`; `place` names the value in the
    /// reason, such as `query parameter 'limit'` or `body`.
    pub fn validate(&'a self, schema: &Value, value: &Value, place: &str) -> Result<(), String> {
        let at = At {
            path: place.to_string(),
            depth: 0,
            validator: self,
        };
        at.check(schema, value)
    }
}

impl<'a> At<'a> {
    /// The same place, one level down: a property or an array item.
    pub fn child(&self, key: &str) -> At<'a> {
        At {
            path: format!("{}/{key}", self.path),
            depth: self.depth + 1,
            validator: self.validator,
        }
    }

    /// The same place, for a schema applied through a combinator.
    pub fn nested(&self) -> At<'a> {
        At {
            path: self.path.clone(),
            depth: self.depth + 1,
            validator: self.validator,
        }
    }

    pub fn spec(&self) -> &'a Spec {
        self.validator.spec
    }

    /// A failure at this place.
    pub fn fail<T>(&self, reason: impl std::fmt::Display) -> Result<T, String> {
        let path = if self.path.is_empty() {
            "/"
        } else {
            &self.path
        };
        Err(format!("[Path '{path}'] {reason}"))
    }

    pub fn check(&self, schema: &Value, value: &Value) -> Result<(), String> {
        if self.depth > MAX_DEPTH {
            return self.fail("the schema nests too deeply");
        }
        let schema = self.spec().deref(schema);
        if value.is_null() && schema.get("nullable").and_then(Value::as_bool) == Some(true) {
            return Ok(());
        }
        scalars::check(self, schema, value)?;
        strings::check(self, schema, value)?;
        arrays::check(self, schema, value)?;
        objects::check(self, schema, value)?;
        combinators::check(self, schema, value)
    }
}
