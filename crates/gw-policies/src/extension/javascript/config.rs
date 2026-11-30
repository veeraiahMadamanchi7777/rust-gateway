use super::engine::Script;
use gw_core::{ConfigError, PolicyDef};
use gw_kit::ElementReader;
use std::time::Duration;

/// Used when the policy has no `timeLimit` attribute.
const DEFAULT_TIME_LIMIT_MS: u64 = 200;

/// Read the scripts, properties and time limit of a `<Javascript>` policy.
/// `<Source>` wins over `<ResourceURL>`; `<IncludeURL>` files run first,
/// in the order listed.
pub fn script(def: &PolicyDef) -> Result<Script, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    let mut sources = Vec::new();
    for include in def.config.children_named("IncludeURL") {
        sources.push(resource(def, reader, "IncludeURL", &include.text)?);
    }
    sources.push(match (reader.text("Source"), reader.text("ResourceURL")) {
        (Some(source), _) => source.to_string(),
        (None, Some(url)) => resource(def, reader, "ResourceURL", url)?,
        (None, None) => {
            let problem = "NoResourceURLOrSource: is required unless <Source> is given";
            return Err(reader.error("ResourceURL", problem));
        }
    });
    let mut properties = serde_json::Map::new();
    let list = reader.child("Properties");
    for property in list
        .iter()
        .flat_map(|p| p.element().children_named("Property"))
    {
        let name = property.attr("name").unwrap_or_default().to_string();
        properties.insert(name, property.text.clone().into());
    }
    let limit = match reader.attr("timeLimit").map(str::parse::<u64>) {
        None => DEFAULT_TIME_LIMIT_MS,
        Some(Ok(limit)) if limit > 0 => limit,
        Some(_) => {
            return Err(ConfigError::new(
                &def.name,
                "`timeLimit` must be a number above 0",
            ))
        }
    };
    Ok(Script {
        sources,
        properties: serde_json::Value::Object(properties).to_string(),
        time_limit: Duration::from_millis(limit),
    })
}

/// The text of a `jsc://file.js` resource in the bundle.
fn resource(
    def: &PolicyDef,
    reader: ElementReader<'_>,
    element: &str,
    url: &str,
) -> Result<String, ConfigError> {
    if url.is_empty() {
        let problem = "NoResourceURLOrSource: the resource URL is empty";
        return Err(reader.error(element, problem));
    }
    let Some((kind, path)) = url.split_once("://") else {
        let problem = format!("InvalidResourceUrlFormat: `{url}` is not of the form jsc://file");
        return Err(reader.error(element, &problem));
    };
    if kind != "jsc" {
        let problem = format!("WrongResourceType: `{url}` is not a jsc resource");
        return Err(reader.error(element, &problem));
    }
    match def.resources.get(&format!("jsc/{path}")) {
        Some(bytes) => Ok(String::from_utf8_lossy(bytes).into_owned()),
        None => {
            let problem = format!("InvalidResourceUrlReference: `{url}` does not exist");
            Err(reader.error(element, &problem))
        }
    }
}
