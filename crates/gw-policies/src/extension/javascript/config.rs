use super::check::compile_error;
use super::program::Program;
use gw_core::{ConfigError, PolicyDef};
use gw_domain::SslInfo;
use gw_kit::ElementReader;
use std::time::Duration;

/// Used when the policy has no `timeLimit` attribute.
const DEFAULT_TIME_LIMIT_MS: u64 = 200;

/// A script that compiles, with the name it has in fault strings.
fn checked(def: &PolicyDef, name: &str, text: String) -> Result<(String, String), ConfigError> {
    match compile_error(&text) {
        None => Ok((name.to_string(), text)),
        Some((line, problem)) => Err(ConfigError::new(
            &def.name,
            format!("{name} does not compile: {problem} (line {line})"),
        )),
    }
}

fn time_limit(def: &PolicyDef, reader: ElementReader<'_>) -> Result<Duration, ConfigError> {
    match reader.attr("timeLimit").map(str::parse::<u64>) {
        None => Ok(Duration::from_millis(DEFAULT_TIME_LIMIT_MS)),
        Some(Ok(limit)) if limit > 0 => Ok(Duration::from_millis(limit)),
        Some(_) => Err(ConfigError::new(
            &def.name,
            "`timeLimit` must be a number above 0",
        )),
    }
}

/// Read the scripts, properties and time limit of a `<Javascript>` policy.
/// `<Source>` wins over `<ResourceURL>`; `<IncludeURL>` files run first,
/// in the order listed.
pub fn program(def: &PolicyDef) -> Result<Program, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    let mut sources = Vec::new();
    for include in def.config.children_named("IncludeURL") {
        let (name, text) = resource(def, reader, "IncludeURL", &include.text)?;
        sources.push(checked(def, &name, text)?);
    }
    sources.push(match (reader.text("Source"), reader.text("ResourceURL")) {
        (Some(source), _) => checked(def, "Source", source.to_string())?,
        (None, Some(url)) => {
            let (name, text) = resource(def, reader, "ResourceURL", url)?;
            checked(def, &name, text)?
        }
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
    let properties = serde_json::Value::Object(properties).to_string();
    Ok(Program::new(&sources, properties, time_limit(def, reader)?))
}

/// The file name and text of a `jsc://file.js` resource in the bundle.
fn resource(
    def: &PolicyDef,
    reader: ElementReader<'_>,
    element: &str,
    url: &str,
) -> Result<(String, String), ConfigError> {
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
        Some(bytes) => Ok((
            path.to_string(),
            String::from_utf8_lossy(bytes).into_owned(),
        )),
        None => {
            let problem = format!("InvalidResourceUrlReference: `{url}` does not exist");
            Err(reader.error(element, &problem))
        }
    }
}

/// `<SSLInfo>`, read as a TargetEndpoint's.
pub fn ssl_info(def: &PolicyDef) -> Result<Option<SslInfo>, ConfigError> {
    let element = def.config.child("SSLInfo");
    let info = element.map(SslInfo::parse).transpose();
    info.map_err(|problem| ConfigError::new(&def.name, problem))
}
