//! JSONThreatProtection: rejects JSON payloads that exceed limits on
//! depth, array and object sizes, and name and string lengths.

use async_trait::async_trait;
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef, Variables};
use gw_kit::{ElementReader, FaultSpec, MessageRef, ResponseFrom};
use serde_json::Value;
use std::sync::Arc;

gw_kit::fault_catalog! { "steps.jsonthreatprotection", failed = "jsonattack" =>
    EXECUTION_FAILED: ExecutionFailed, 500, "JSONThreatProtection[{0}]: Execution failed. reason: JSONThreatProtection[{0}]: {1}";
    SOURCE_UNAVAILABLE: SourceUnavailable, 500, "JSONThreatProtection[{0}]: Source {1} is not available";
    NON_MESSAGE_VARIABLE: NonMessageVariable, 500, "JSONThreatProtection[{0}]: Variable {1} does not resolve to a Message";
}

/// Limits; `None` means not enforced.
struct Limits {
    array_elements: Option<usize>,
    container_depth: Option<usize>,
    object_entries: Option<usize>,
    name_length: Option<usize>,
    string_length: Option<usize>,
}

struct JsonThreatProtection {
    name: String,
    source: String,
    limits: Limits,
}

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    // A missing or negative value means no limit.
    let limit = |child: &str| Ok(reader.integer(child)?.and_then(|n| usize::try_from(n).ok()));
    Ok(Arc::new(JsonThreatProtection {
        name: def.name.clone(),
        source: reader.text("Source").unwrap_or("request").to_string(),
        limits: Limits {
            array_elements: limit("ArrayElementCount")?,
            container_depth: limit("ContainerDepth")?,
            object_entries: limit("ObjectEntryCount")?,
            name_length: limit("ObjectEntryNameLength")?,
            string_length: limit("StringValueLength")?,
        },
    }))
}

fn over(limit: Option<usize>, actual: usize) -> bool {
    limit.is_some_and(|limit| actual > limit)
}

impl Limits {
    /// The first limit a value breaks, as the reason of the fault.
    fn check(&self, value: &Value, depth: usize) -> Result<(), &'static str> {
        let children: Vec<&Value> = match value {
            Value::String(text) if over(self.string_length, text.chars().count()) => {
                return Err("Exceeded string value length");
            }
            Value::Array(items) if over(self.array_elements, items.len()) => {
                return Err("Exceeded array element count");
            }
            Value::Object(map) if over(self.object_entries, map.len()) => {
                return Err("Exceeded object entry count");
            }
            Value::Object(map)
                if map
                    .keys()
                    .any(|k| over(self.name_length, k.chars().count())) =>
            {
                return Err("Exceeded object entry name length");
            }
            Value::Array(items) => items.iter().collect(),
            Value::Object(map) => map.values().collect(),
            _ => return Ok(()),
        };
        if over(self.container_depth, depth + 1) {
            return Err("Exceeded container depth");
        }
        children
            .into_iter()
            .try_for_each(|child| self.check(child, depth + 1))
    }
}

impl JsonThreatProtection {
    fn fail(&self, ctx: &mut MessageContext, spec: FaultSpec, detail: &str) -> Fault {
        spec.raise(ctx, &self.name, &[&self.name, detail])
    }
}

#[async_trait]
impl Policy for JsonThreatProtection {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let Some(message) =
            MessageRef::parse_exact(&self.source).read(ctx, ResponseFrom::ResponseFlow)
        else {
            let spec = match ctx.get(&self.source) {
                Some(_) => NON_MESSAGE_VARIABLE,
                None => SOURCE_UNAVAILABLE,
            };
            return Err(self.fail(ctx, spec, &self.source));
        };
        let content_type = message.headers.get("Content-Type").unwrap_or_default();
        if !content_type.to_ascii_lowercase().contains("json") {
            return Ok(());
        }
        let checked = match serde_json::from_slice::<Value>(&message.body) {
            Ok(document) => self.limits.check(&document, 0).map_err(str::to_string),
            Err(e) => Err(format!("Invalid JSON: {e}")),
        };
        checked.map_err(|reason| self.fail(ctx, EXECUTION_FAILED, &reason))
    }
}
