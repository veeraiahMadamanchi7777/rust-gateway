//! Resources and methods: a conditional flow each, by path pattern and
//! verb, under the API's base path. A method's integration decides where
//! its calls go and becomes a plugin of its route for its jump.

use super::aws_calls::Refusal;
use super::pattern::{method_label, pattern, route_name};
use super::server::ApiSeen;
use super::{integration, Reading};
use crate::fields::Fields;
use crate::model::{Plugin, Route, Scope};
use crate::report::Entry;
use serde_json::Value;

const VERBS: [&str; 8] = [
    "get", "put", "post", "delete", "options", "head", "patch", "trace",
];
const ANY: &str = "x-amazon-apigateway-any-method";

/// One method of one resource.
struct Method<'a> {
    api: &'a ApiSeen,
    resource: &'a str,
    /// Upper case; `ANY` for every verb.
    verb: String,
}

impl Method<'_> {
    fn label(&self) -> String {
        method_label(&self.verb, self.resource)
    }
}

fn defaults(fields: &mut Fields) {
    let described = ["parameters", "responses", "requestBody", "operationId"];
    fields.covered(&described);
    fields.covered(&["summary", "description", "tags", "deprecated"]);
    fields.covered(&["x-amazon-apigateway-request-validator", "isDefaultRoute"]);
}

/// The method's integration, read; why not when it cannot be.
fn integration_of(
    method: &Method,
    fields: &mut Fields,
    cx: &Reading,
) -> Result<integration::Read, String> {
    let found = fields.value("x-amazon-apigateway-integration");
    let found = found.ok_or(integration::missing(method.api.template))?;
    integration::read((method.resource, &method.verb), &found, method.api, cx)
}

impl Method<'_> {
    /// One of the method's plugins: its integration, its authorization.
    fn plugin(&self, name: &str, what: &str, config: Value) -> Plugin {
        Plugin {
            label: format!("{what} `{name}` (`{}`)", self.label()),
            name: name.to_string(),
            scope: Scope::Route(self.api.name.clone(), self.route_name()),
            consumer: None,
            config,
            order: 0,
        }
    }

    fn route_name(&self) -> String {
        route_name(&self.verb, self.resource)
    }
}

/// The method's authorization checks as plugins.
fn checks(method: &Method, fields: &mut Fields, cx: &Reading) -> Result<Vec<Plugin>, String> {
    super::security::legacy(fields.value("x-amazon-apigateway-auth"))?;
    let security = fields.value("security");
    let security = security.unwrap_or(method.api.security.clone());
    let checks = super::security::plugins(&security, method.api, cx)?;
    let plugin = |(name, config): (String, Value)| method.plugin(&name, "authorization", config);
    Ok(checks.into_iter().map(plugin).collect())
}

/// The method's integration and its plugins (authorization first);
/// why not when either cannot be translated.
fn read_method(
    method: &Method,
    fields: &mut Fields,
    cx: &Reading,
) -> Result<(integration::Read, Vec<Plugin>), Refusal> {
    let (read, checks) = (
        integration_of(method, fields, cx),
        checks(method, fields, cx),
    );
    let (mut read, mut plugins) = match (read, checks) {
        (Ok(read), Ok(checks)) => (read, checks),
        (read, checks) => return Err((read.err(), checks.err())),
    };
    if method.verb == "OPTIONS" && read.kind == "mock" {
        if let Some(cors) = super::cors::from_mock(&read.config) {
            (read.kind, read.config) = ("cors".into(), cors);
        }
    }
    let config = std::mem::take(&mut read.config);
    plugins.push(method.plugin(&read.kind, "integration", config));
    Ok((read, plugins))
}

/// The route of a method, and its integration as a plugin.
fn route(method: &Method, value: &Value, cx: &mut Reading) -> Option<Route> {
    let label = format!("method `{}`", method.label());
    let mut fields = Fields::new(value);
    defaults(&mut fields);
    let (read, plugins) = match read_method(method, &mut fields, cx) {
        Ok(found) => found,
        Err(refusal) => {
            let integration = &value["x-amazon-apigateway-integration"];
            let (api, label) = (&method.api.name, method.label());
            super::aws_calls::refuse(api, label, integration, refusal, cx);
            return None;
        }
    };
    let own = fields.value("x-amazon-apigateway-request-validator");
    let validator =
        super::validators::plugin(method.api, &method.route_name(), &method.label(), own);
    let at = plugins.len() - 1;
    let mut plugins = plugins;
    plugins.splice(at..at, validator);
    cx.export.plugins.extend(plugins);
    if let Some(invoked) = &read.invoked {
        super::lambda_report::used(invoked, method.api, method.label(), cx);
    }
    let mut notes = read.notes.clone();
    notes.extend(fields.unread_notes());
    cx.report.add(Entry::with_notes(label, notes));
    let route = Route {
        name: method.route_name(),
        paths: vec![method.api.base_path.clone()],
        methods: match method.verb.as_str() {
            "ANY" => Vec::new(),
            verb => vec![verb.to_string()],
        },
        strip_path: true,
        pattern: Some(pattern(method.resource)),
        destination: read.destination.clone(),
        ..Route::default()
    };
    Some(super::lambda_target::signed(route, &read))
}

/// Every method of one resource.
fn resource(api: &ApiSeen, path: &str, item: &Value, cx: &mut Reading) -> Vec<Route> {
    let mut found = Vec::new();
    if let Some((function, _)) = super::intrinsic::function(item) {
        let label = format!("path `{path}`");
        let reason = format!(
            "its methods are chosen by `{function}` when the stack is deployed; give the \
             resolved definition"
        );
        cx.report.add(Entry::not_translated(label, reason));
        return found;
    }
    let Some(item) = item.as_object() else {
        return found;
    };
    for (key, value) in item {
        let verb = match key.as_str() {
            ANY => "ANY".to_string(),
            verb if VERBS.contains(&verb) => verb.to_uppercase(),
            _ => continue,
        };
        let method = Method {
            api,
            resource: path,
            verb,
        };
        found.extend(route(&method, value, cx));
    }
    found
}

/// The routes of every resource of the API `api`.
/// The routes of every resource of the API `api`, and how many methods
/// it has.
pub fn read(api: &ApiSeen, paths: &Value, cx: &mut Reading) -> (Vec<Route>, usize) {
    let mut routes = Vec::new();
    let mut methods = 0;
    for (path, item) in paths.as_object().into_iter().flatten() {
        let keys = item.as_object().into_iter().flatten().map(|(k, _)| k);
        methods += keys
            .filter(|k| *k == ANY || VERBS.contains(&k.as_str()))
            .count();
        routes.extend(resource(api, path, item, cx));
    }
    (routes, methods)
}
