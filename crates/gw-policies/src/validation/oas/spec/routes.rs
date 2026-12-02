//! The path patterns of `paths`, compiled at deployment. A template such as
//! `/pets/{petId}` matches one path segment per variable. Concrete paths
//! are tried before templated ones, as OpenAPI 3.0 asks.

use regex::Regex;
use serde_json::{Map, Value};

pub struct Route {
    /// The key under `paths`.
    pub template: String,
    regex: Regex,
    names: Vec<String>,
}

#[derive(Default)]
pub struct Routes(Vec<Route>);

impl Routes {
    pub fn build(paths: &Map<String, Value>) -> Result<Routes, String> {
        let mut routes = paths
            .keys()
            .map(|template| route(template))
            .collect::<Result<Vec<_>, _>>()?;
        routes.sort_by_key(|route| route.names.len());
        Ok(Routes(routes))
    }

    /// The first route matching `path`, with its variables' raw values.
    pub fn find(&self, path: &str) -> Option<(&Route, Vec<(String, String)>)> {
        self.0.iter().find_map(|route| {
            let captures = route.regex.captures(path)?;
            let values = route
                .names
                .iter()
                .zip(captures.iter().skip(1))
                .map(|(name, value)| (name.clone(), value.map_or("", |m| m.as_str()).to_string()))
                .collect();
            Some((route, values))
        })
    }
}

fn route(template: &str) -> Result<Route, String> {
    let mut pattern = String::from("^");
    let mut names = Vec::new();
    let mut rest = template;
    while let Some(open) = rest.find('{') {
        let close = rest[open..]
            .find('}')
            .map(|at| open + at)
            .ok_or_else(|| format!("the path '{template}' has an unclosed '{{'"))?;
        pattern.push_str(&regex::escape(&rest[..open]));
        pattern.push_str("([^/]+)");
        names.push(rest[open + 1..close].to_string());
        rest = &rest[close + 1..];
    }
    pattern.push_str(&regex::escape(rest));
    pattern.push('$');
    let regex = Regex::new(&pattern).map_err(|e| e.to_string())?;
    Ok(Route {
        template: template.to_string(),
        regex,
        names,
    })
}
