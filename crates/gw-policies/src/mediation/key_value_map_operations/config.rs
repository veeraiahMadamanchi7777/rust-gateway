use super::record::Entry;
use gw_core::{ConfigError, Variables};
use gw_kit::{ElementReader, RefOrValue};

/// The parts of a `<Key>`, joined with a double underscore.
pub struct KeyParts(Vec<RefOrValue>);

/// The key Apigee writes when a `<Put>` key is null.
const EMPTY_KEY: &str = "__$$_EDGE_KVM_EMPTY_KEY_$$__";

/// The `<Scope>` values the page lists.
const SCOPES: [&str; 4] = ["organization", "environment", "apiproxy", "policy"];

/// `<Scope>`, `environment` when absent; any other value is refused.
pub fn scope(policy: ElementReader<'_>) -> Result<String, ConfigError> {
    let scope = policy.text("Scope").unwrap_or("environment").to_lowercase();
    match SCOPES.contains(&scope.as_str()) {
        true => Ok(scope),
        false => Err(policy.error(
            "Scope",
            &format!("must be one of {SCOPES:?}, found `{scope}`"),
        )),
    }
}

impl KeyParts {
    fn parse(parent: ElementReader<'_>) -> Result<Self, ConfigError> {
        let parts: Vec<RefOrValue> = parent
            .child("Key")
            .map(|key| {
                key.element()
                    .children_named("Parameter")
                    .map(RefOrValue::parse)
                    .collect()
            })
            .unwrap_or_default();
        if parts.is_empty() || parts.iter().any(RefOrValue::is_empty) {
            let problem = "KeyIsMissing: needs at least one <Parameter> with a value or a ref";
            return Err(parent.error("Key", problem));
        }
        Ok(KeyParts(parts))
    }

    pub fn resolve(&self, vars: &dyn Variables) -> String {
        let parts: Vec<String> = self
            .0
            .iter()
            .map(|p| p.resolve(vars).unwrap_or_default())
            .collect();
        parts.join("__")
    }

    /// The key a `<Put>` writes: a key that resolves to nothing is
    /// Apigee's documented empty-key entry.
    pub fn resolve_for_put(&self, vars: &dyn Variables) -> String {
        let key = self.resolve(vars);
        match key.trim_matches('_').is_empty() {
            true => EMPTY_KEY.to_string(),
            false => key,
        }
    }
}

pub enum Operation {
    Get {
        assign_to: String,
        /// 1-based; `None` reads every value.
        index: Option<usize>,
        key: KeyParts,
    },
    Put {
        overwrite: bool,
        key: KeyParts,
        values: Vec<RefOrValue>,
    },
    Delete {
        key: KeyParts,
    },
}

pub fn operations(policy: ElementReader<'_>) -> Result<Vec<Operation>, ConfigError> {
    let mut out = Vec::new();
    for element in &policy.element().children {
        let reader = match element.name.as_str() {
            "Get" | "Put" | "Delete" => ElementReader::new("", element),
            _ => continue,
        };
        let key = KeyParts::parse(reader).map_err(|e| policy.error(&element.name, &e.message))?;
        out.push(match element.name.as_str() {
            "Get" => get(policy, reader, key)?,
            "Put" => Operation::Put {
                overwrite: element.bool_attr("override", true),
                key,
                values: element
                    .children_named("Value")
                    .map(RefOrValue::parse)
                    .collect(),
            },
            _ => Operation::Delete { key },
        });
    }
    if out.is_empty() {
        return Err(policy.error("Get", "or <Put> or <Delete> is required"));
    }
    Ok(out)
}

fn get(
    policy: ElementReader<'_>,
    reader: ElementReader<'_>,
    key: KeyParts,
) -> Result<Operation, ConfigError> {
    let assign_to = reader
        .attr("assignTo")
        .ok_or_else(|| policy.error("Get", "needs an `assignTo` attribute"))?;
    let index = match reader.attr("index").map(str::parse::<usize>) {
        None => None,
        Some(Ok(index)) if index > 0 => Some(index),
        Some(_) => return Err(policy.error("Get", "InvalidIndex: `index` starts at 1")),
    };
    Ok(Operation::Get {
        assign_to: assign_to.to_string(),
        index,
        key,
    })
}

/// `<InitialEntries>`: literal keys and values written when the policy
/// first runs.
pub fn initial_entries(policy: ElementReader<'_>) -> Result<Vec<Entry>, ConfigError> {
    let Some(initial) = policy.child("InitialEntries") else {
        return Ok(Vec::new());
    };
    let mut out = Vec::new();
    for entry in initial.children("Entry") {
        let key = KeyParts::parse(entry).map_err(|e| initial.error("Entry", &e.message))?;
        literals_only(initial, entry)?;
        let literal = |v| RefOrValue::parse(v).literal_value().cloned();
        let values: Vec<String> = entry
            .element()
            .children_named("Value")
            .filter_map(literal)
            .collect();
        if values.is_empty() {
            return Err(initial.error("Entry", "ValueIsMissing: needs at least one <Value>"));
        }
        let name = key
            .0
            .iter()
            .filter_map(RefOrValue::literal_value)
            .map(String::as_str)
            .collect::<Vec<_>>()
            .join("__");
        out.push(Entry { name, values });
    }
    Ok(out)
}

/// Keys and values under `<InitialEntries>` must be literals.
fn literals_only(initial: ElementReader<'_>, entry: ElementReader<'_>) -> Result<(), ConfigError> {
    let parameters = entry
        .child("Key")
        .into_iter()
        .flat_map(|k| k.children("Parameter"));
    let mut parts = parameters.chain(entry.children("Value"));
    match parts.any(|part| part.attr("ref").is_some()) {
        true => Err(initial.error("Entry", "keys and values must be literals, not `ref`")),
        false => Ok(()),
    }
}
