//! `<AdditionalClaims>` and `<AdditionalHeaders>`: named values with a
//! type, set by GenerateJWT and required by VerifyJWT.

use gw_core::{ConfigError, Variables};
use gw_expr::Template;
use gw_kit::{ElementReader, RefOrValue};
use serde_json::Value;

#[derive(Debug, Clone, Copy, PartialEq)]
enum Kind {
    String,
    Number,
    Boolean,
    Map,
}

#[derive(Debug, Clone)]
pub struct ClaimSpec {
    pub name: String,
    value: RefOrValue<String>,
    kind: Kind,
    array: bool,
}

/// Which container is read; decides reserved names and error names.
pub enum Container {
    Claims,
    Headers,
}

impl Container {
    fn element(&self) -> &'static str {
        match self {
            Container::Claims => "AdditionalClaims",
            Container::Headers => "AdditionalHeaders",
        }
    }

    fn noun(&self) -> &'static str {
        match self {
            Container::Claims => "Claim",
            Container::Headers => "Header",
        }
    }

    fn reserved(&self) -> &'static [&'static str] {
        match self {
            Container::Claims => &["kid", "iss", "sub", "aud", "iat", "exp", "nbf", "jti"],
            Container::Headers => &["alg", "typ"],
        }
    }
}

fn spec(claim: &ElementReader, container: &Container) -> Result<ClaimSpec, ConfigError> {
    let noun = container.noun();
    let error = |code: &str| claim.error("Claim", &format!("is invalid ({code}{noun})"));
    let name = claim.attr("name").filter(|n| !n.is_empty());
    let name = name.ok_or_else(|| error("MissingNameForAdditional"))?;
    if container.reserved().contains(&name) {
        return Err(error("InvalidNameForAdditional"));
    }
    let kind = match claim.attr("type").unwrap_or("string") {
        "string" => Kind::String,
        "number" => Kind::Number,
        "boolean" => Kind::Boolean,
        "map" => Kind::Map,
        _ => return Err(error("InvalidTypeForAdditional")),
    };
    let array = match claim.attr("array").unwrap_or("false") {
        "true" => true,
        "false" => false,
        _ => return Err(claim.error("Claim", "is invalid (InvalidValueOfArrayAttribute)")),
    };
    let literal = Some(claim.element().text.clone()).filter(|t| !t.is_empty());
    Ok(ClaimSpec {
        name: name.to_string(),
        value: RefOrValue::new(claim.attr("ref"), literal),
        kind,
        array,
    })
}

pub fn read(policy: &ElementReader, container: Container) -> Result<Vec<ClaimSpec>, ConfigError> {
    let Some(holder) = policy.child(container.element()) else {
        return Ok(Vec::new());
    };
    holder
        .children("Claim")
        .map(|claim| spec(&claim, &container))
        .collect()
}

/// Text that may be a message template, rendered against the variables.
pub fn render(text: &str, vars: &dyn Variables) -> String {
    match Template::parse(text) {
        Ok(template) => template.render(vars),
        Err(_) => text.to_string(),
    }
}

impl ClaimSpec {
    fn typed(&self, text: &str) -> Value {
        let parsed = || serde_json::from_str::<Value>(text).ok();
        let typed = match self.kind {
            Kind::String => None,
            Kind::Number => parsed().filter(Value::is_number),
            Kind::Boolean => parsed().filter(Value::is_boolean),
            Kind::Map => parsed().filter(Value::is_object),
        };
        typed.unwrap_or_else(|| Value::String(text.to_string()))
    }

    /// The claim's value; `None` when its variable is not set.
    pub fn value(&self, vars: &dyn Variables) -> Option<Value> {
        let text = render(&self.value.resolve(vars)?, vars);
        if !self.array {
            return Some(self.typed(&text));
        }
        // A JSON array as it is, otherwise a comma-separated list.
        let given = serde_json::from_str::<Value>(&text)
            .ok()
            .filter(Value::is_array);
        let split = || {
            text.split(',')
                .map(|item| self.typed(item.trim()))
                .collect()
        };
        Some(given.unwrap_or_else(|| Value::Array(split())))
    }
}
