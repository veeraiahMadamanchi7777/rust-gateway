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
        }
    }
}

/// Builds the target of an element that has a `name` attribute.
type NamedTarget = fn(String) -> Target;

pub struct RegexConfig {
    pub name: String,
    pub source: String,
    pub ignore_unresolved: bool,
    pub checks: Vec<Check>,
}

fn error(policy: &str, code: &str, detail: &str) -> ConfigError {
    ConfigError::new(
        policy,
        format!("RegularExpressionProtection {policy}: {detail} ({code})"),
    )
}

fn patterns(policy: &str, holder: &ElementReader) -> Result<Vec<Regex>, ConfigError> {
    let context = holder.element().name.as_str();
    let compiled: Vec<Regex> = holder
        .children("Pattern")
        .map(|pattern| {
            let text = pattern.element().text.as_str();
            let detail = format!("Invalid Regular Expression {text}, Context {context}");
            Regex::new(text).map_err(|_| error(policy, "InvalidRegularExpression", &detail))
        })
        .collect::<Result<_, _>>()?;
    match compiled.is_empty() {
        true => {
            let detail = format!("No patterns to enforce in {context}");
            Err(error(policy, "NoPatternsToEnforce", &detail))
        }
        false => Ok(compiled),
    }
}

fn json_checks(policy: &str, payload: &ElementReader) -> Result<Vec<Check>, ConfigError> {
    let check = |path: ElementReader| {
        let expression = path.text("Expression").unwrap_or_default();
        if expression.is_empty() {
            return Err(error(
                policy,
                "EmptyJSONPathExpression",
                "Empty JSONPath expression",
            ));
        }
        let detail = format!("Failed to compile jsonpath {expression}. Context JSONPath");
        let parsed = JsonPath::parse(expression);
        Ok(Check {
            target: Target::JsonPath(
                parsed.map_err(|_| error(policy, "JSONPathCompilationFailed", &detail))?,
            ),
            patterns: patterns(policy, &path)?,
        })
    };
    payload.children("JSONPath").map(check).collect()
}

pub fn read(def: &PolicyDef) -> Result<RegexConfig, ConfigError> {
    let policy = def.name.as_str();
    let reader = ElementReader::new(policy, &def.config);
    if reader.child("XMLPayload").is_some() {
        return Err(reader.error("XMLPayload", "is not supported by this gateway yet"));
    }
    let named: [(&str, NamedTarget); 4] = [
        ("QueryParam", Target::QueryParam),
        ("Header", Target::Header),
        ("FormParam", Target::FormParam),
        ("Variable", Target::Variable),
    ];
    let mut checks = Vec::new();
    for path in reader.children("URIPath") {
        checks.push(Check {
            target: Target::UriPath,
            patterns: patterns(policy, &path)?,
        });
    }
    for (element, target) in named {
        for holder in reader.children(element) {
            checks.push(Check {
                target: target(holder.attr("name").unwrap_or_default().to_string()),
                patterns: patterns(policy, &holder)?,
            });
        }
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
