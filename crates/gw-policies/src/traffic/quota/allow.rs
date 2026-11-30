use gw_core::{ConfigError, Variables};
use gw_kit::{ElementReader, RefOrValue};

/// Apigee's default for `<Allow>` without a count.
const DEFAULT_COUNT: u64 = 2000;

/// The `<Allow>` element: one limit, or a limit per class.
#[derive(Debug, Clone)]
pub enum Allow {
    Count(RefOrValue<u64>),
    Classes {
        reference: String,
        limits: Vec<(String, u64)>,
    },
}

/// The limit that applies to one request.
pub struct Allowed {
    /// `None` when the request's class has no `<Allow>`: always a violation.
    pub count: Option<u64>,
    pub class: Option<String>,
}

impl Allow {
    /// Read `<Allow>` from a `<Quota>` or `<DefaultConfig>` element.
    pub fn read(parent: &ElementReader) -> Result<Option<Allow>, ConfigError> {
        let Some(allow) = parent.child("Allow") else {
            return Ok(None);
        };
        let number = |text: &str| {
            let problem = format!("has a count that is not a whole number: `{text}`");
            text.parse::<u64>()
                .map_err(|_| parent.error("Allow", &problem))
        };
        if let Some(class) = allow.child("Class") {
            let reference = class.attr("ref").unwrap_or_default().to_string();
            let limits = class
                .children("Allow")
                .map(|a| {
                    let name = a.attr("class").unwrap_or_default().to_string();
                    Ok((name, number(a.attr("count").unwrap_or_default())?))
                })
                .collect::<Result<_, ConfigError>>()?;
            return Ok(Some(Allow::Classes { reference, limits }));
        }
        let text = Some(allow.element().text.as_str()).filter(|t| !t.is_empty());
        let count = match allow.attr("count").or(text) {
            Some(text) => number(text)?,
            None => DEFAULT_COUNT,
        };
        let value = RefOrValue::new(allow.attr("countRef"), Some(count));
        Ok(Some(Allow::Count(value)))
    }

    pub fn has_classes(&self) -> bool {
        matches!(self, Allow::Classes { .. })
    }

    pub fn resolve(&self, vars: &dyn Variables) -> Allowed {
        match self {
            Allow::Count(count) => Allowed {
                count: count.resolve(vars),
                class: None,
            },
            Allow::Classes { reference, limits } => {
                let class = vars
                    .get(reference)
                    .map(|v| v.to_string())
                    .unwrap_or_default();
                let count = limits.iter().find(|(name, _)| *name == class).map(|l| l.1);
                Allowed {
                    count,
                    class: Some(class),
                }
            }
        }
    }
}
