//! What the policy reads from its configuration, and the specification it
//! names, compiled at deployment.

use super::spec::Spec;
use gw_core::{ConfigError, PolicyDef, Variables};
use gw_expr::Template;
use gw_kit::ElementReader;
use std::collections::HashMap;
use std::sync::Arc;

/// `<Options>`. Every `AllowUnspecifiedParameters` child defaults to true.
pub struct Options {
    #[allow(dead_code)] // read by the body check, the next step
    pub validate_body: bool,
    pub allow_header: bool,
    pub allow_query: bool,
    pub allow_cookie: bool,
}

pub fn options(reader: &ElementReader) -> Result<Options, ConfigError> {
    let empty = gw_core::Element::new("Options");
    let options = reader.child("Options");
    let options = options.unwrap_or_else(|| ElementReader::new("", &empty));
    let allow = options.child("AllowUnspecifiedParameters");
    let flag = |child: &str| allow.as_ref().map_or(Ok(true), |a| a.bool(child, true));
    Ok(Options {
        validate_body: options.bool("ValidateMessageBody", false)?,
        allow_header: flag("Header")?,
        allow_query: flag("Query")?,
        allow_cookie: flag("Cookie")?,
    })
}

/// `<OASResource>`: one specification, or a message template choosing
/// among every specification in `resources/oas` when the policy runs.
pub enum Resource {
    Fixed(String, Arc<Spec>),
    Template(Template, HashMap<String, Arc<Spec>>),
}

impl Resource {
    /// The resource URL and its specification for this message.
    pub fn select(&self, vars: &dyn Variables) -> (String, Option<Arc<Spec>>) {
        match self {
            Resource::Fixed(url, spec) => (url.clone(), Some(spec.clone())),
            Resource::Template(template, specs) => {
                let url = template.render(vars);
                let spec = specs.get(url.trim()).cloned();
                (url, spec)
            }
        }
    }
}

pub fn resource(def: &PolicyDef, reader: &ElementReader) -> Result<Resource, ConfigError> {
    let url = reader.required("OASResource")?.trim();
    if !url.contains('{') {
        return Ok(Resource::Fixed(url.to_string(), load(def, reader, url)?));
    }
    let template = reader
        .template("OASResource")?
        .expect("the element is present");
    let mut specs = HashMap::new();
    for path in def.resources.keys() {
        let name = path.strip_prefix("oas/").filter(|n| is_spec_file(n));
        if let Some(name) = name {
            let url = format!("oas://{name}");
            specs.insert(url.clone(), load(def, reader, &url)?);
        }
    }
    Ok(Resource::Template(template, specs))
}

/// Apigee's deployment errors: `BadResourceURL`, `ResourceDoesNotExist`,
/// `ResourceCompileFailed`.
fn load(def: &PolicyDef, reader: &ElementReader, url: &str) -> Result<Arc<Spec>, ConfigError> {
    let fail =
        |error: &str, problem: String| reader.error("OASResource", &format!("{error}: {problem}"));
    let Some(name) = url.strip_prefix("oas://").filter(|n| !n.is_empty()) else {
        return Err(fail(
            "BadResourceURL",
            format!("`{url}` is not of the form oas://name.yaml"),
        ));
    };
    let json = name.to_ascii_lowercase().ends_with(".json");
    if !is_spec_file(name) {
        let problem = format!("`{url}` is not a .json, .yaml or .yml file");
        return Err(fail("BadResourceURL", problem));
    }
    let Some(bytes) = def.resources.get(&format!("oas/{name}")) else {
        let problem = format!("`{url}` does not exist in resources/oas");
        return Err(fail("ResourceDoesNotExist", problem));
    };
    let spec = Spec::compile(bytes, json)
        .map_err(|e| fail("ResourceCompileFailed", format!("`{url}`: {e}")))?;
    Ok(Arc::new(spec))
}

fn is_spec_file(name: &str) -> bool {
    let lower = name.to_ascii_lowercase();
    [".json", ".yaml", ".yml"]
        .iter()
        .any(|ext| lower.ends_with(ext))
}
