use super::json::json_checks;
use super::patterns::{error, patterns};
use super::xml::{xml_checks, XmlQuery};
use gw_core::{ConfigError, PolicyDef};
use gw_kit::{ElementReader, JsonPath};
use regex::Regex;

/// One place in the message to screen, with its patterns.
pub struct Check {
    pub target: Target,
    pub patterns: Vec<Regex>,
}

pub enum Target {
    UriPath,
    QueryParam(String),
    Header(String),
    FormParam(String),
    Variable(String),
    JsonPath(JsonPath),
    XPath(XmlQuery),
}

impl Target {
    /// The name used in the fault message.
    pub fn label(&self) -> &'static str {
        match self {
            Target::UriPath => "URIPath",
            Target::QueryParam(_) => "QueryParam",
            Target::Header(_) => "Header",
            Target::FormParam(_) => "FormParam",
            Target::Variable(_) => "Variable",
            Target::JsonPath(_) => "JSONPayload",
            Target::XPath(_) => "XMLPayload",
        }
    }
}

/// Builds the target of an element that has a `name` attribute.
type NamedTarget = fn(String) -> Target;

const NAMED: [(&str, NamedTarget); 4] = [
    ("QueryParam", Target::QueryParam),
    ("Header", Target::Header),
    ("FormParam", Target::FormParam),
    ("Variable", Target::Variable),
];

pub struct RegexConfig {
    pub name: String,
    pub source: String,
    pub ignore_unresolved: bool,
    pub checks: Vec<Check>,
}

fn named_checks(policy: &str, reader: &ElementReader) -> Result<Vec<Check>, ConfigError> {
    let mut checks = Vec::new();
    for (element, target) in NAMED {
        for holder in reader.children(element) {
            let name = holder.attr("name").filter(|name| !name.is_empty());
            let name = name.ok_or_else(|| reader.error(element, "requires a name attribute"))?;
            checks.push(Check {
                target: target(name.to_string()),
                patterns: patterns(policy, &holder)?,
            });
        }
    }
    Ok(checks)
}

pub fn read(def: &PolicyDef) -> Result<RegexConfig, ConfigError> {
    let policy = def.name.as_str();
    let reader = ElementReader::new(policy, &def.config);
    let mut checks = Vec::new();
    for path in reader.children("URIPath") {
        checks.push(Check {
            target: Target::UriPath,
            patterns: patterns(policy, &path)?,
        });
    }
    checks.extend(named_checks(policy, &reader)?);
    for payload in reader.children("XMLPayload") {
        checks.extend(xml_checks(policy, &payload)?);
    }
    for payload in reader.children("JSONPayload") {
        checks.extend(json_checks(policy, &payload)?);
    }
    if checks.is_empty() {
        let detail = "at least one of URIPath, QueryParam, Header, FormParam, XMLPayload, \
            JSONPayload is mandatory";
        return Err(error(policy, "NothingToEnforce", detail));
    }
    Ok(RegexConfig {
        name: def.name.clone(),
        source: reader.text("Source").unwrap_or("message").to_string(),
        ignore_unresolved: reader.bool("IgnoreUnresolvedVariables", false)?,
        checks,
    })
}
