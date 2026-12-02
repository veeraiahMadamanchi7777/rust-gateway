//! Kong services: one API proxy each, with the service's routes and its
//! upstream (a URL, or an upstream's targets).

use super::service_target::{tls_note, upstream, url};
use super::{routes, Reading};
use crate::fields::Fields;
use crate::model::{Api, Scope};
use crate::report::Entry;
use serde_json::Value;

fn defaults(fields: &mut Fields) {
    fields.covered(&["id", "tags", "created_at", "updated_at"]);
    fields.defaults(&[("retries", "5"), ("write_timeout", "60000")]);
    fields.defaults(&[("enabled", "true"), ("tls_verify_depth", "null")]);
}

fn properties(fields: &mut Fields) -> Vec<(String, String)> {
    let pairs = [
        ("connect_timeout", "connect.timeout.millis"),
        ("read_timeout", "io.timeout.millis"),
    ];
    let mut found = Vec::new();
    for (kong, apigee) in pairs {
        if let Some(millis) = fields.int(kong) {
            found.push((apigee.to_string(), millis.to_string()));
        }
    }
    found
}

/// The service's routes, its own and those declared at the top level.
fn read_routes(api: &mut Api, values: Vec<Value>, cx: &mut Reading) {
    for (index, value) in values.iter().enumerate() {
        match routes::read(value, &api.name, index) {
            Ok(read) => {
                let scope = Scope::Route(api.name.clone(), read.route.name.clone());
                cx.plugins_of(&read.plugins, scope.clone());
                let refs = [Some(read.route.name.clone()), read.id.clone()];
                for each in refs.into_iter().flatten() {
                    cx.route_refs.insert(each, scope.clone());
                }
                let label = format!("route `{}`", read.route.name);
                cx.report.add(Entry::with_notes(label, read.notes));
                api.routes.push(read.route);
            }
            Err(entry) => {
                cx.report.add(entry);
                dropped(value, &api.name, index, cx);
            }
        }
    }
}

/// A route that was not translated: its plugins, and those naming it,
/// are reported as not translated with it.
fn dropped(route: &Value, service: &str, index: usize, cx: &mut Reading) {
    let name = routes::name_of(route, service, index);
    let scope = Scope::Route(service.to_string(), name.clone());
    let plugins = route["plugins"].as_array().cloned().unwrap_or_default();
    cx.plugins_of(&plugins, scope.clone());
    let id = route["id"].as_str().map(str::to_string);
    for each in [Some(name), id].into_iter().flatten() {
        cx.route_refs.insert(each, scope.clone());
    }
}

fn api(fields: &mut Fields, name: &str, cx: &mut Reading) -> Result<(Api, Vec<String>), String> {
    let url = url(fields)?;
    let mut notes = Vec::new();
    let upstream = upstream(&url, cx, &mut notes);
    tls_note(fields, &mut notes);
    let api = Api {
        name: name.to_string(),
        routes: Vec::new(),
        upstream,
        properties: properties(fields),
    };
    Ok((api, notes))
}

/// A service that is not translated, and what belongs to it: its routes
/// are listed, its plugins and theirs are reported with them.
fn refuse(
    label: String,
    reason: String,
    declared: &[Value],
    fields: &mut Fields,
    cx: &mut Reading,
) {
    cx.report.add(Entry::not_translated(label, reason));
    let service = fields.string("name").unwrap_or_default();
    for (index, route) in declared.iter().enumerate() {
        let name = routes::name_of(route, &service, index);
        dropped(route, &service, index, cx);
        let why = "the service it belongs to was not translated";
        cx.report
            .add(Entry::not_translated(format!("route `{name}`"), why));
    }
    let plugins = fields.value("plugins").unwrap_or_default();
    let plugins = plugins.as_array().cloned().unwrap_or_default();
    cx.plugins_of(&plugins, Scope::Api(service));
}

/// One service, with the routes declared apart from it.
pub fn read(value: &Value, mut extra: Vec<Value>, cx: &mut Reading) {
    let mut fields = super::meta::entity(value);
    defaults(&mut fields);
    let name = fields.string("name").unwrap_or_default();
    let label = format!("service `{name}`");
    if fields.bool("enabled") == Some(false) {
        let remark = "disabled in Kong; nothing was written";
        return cx.report.add(Entry::translated_with(label, remark));
    }
    let own = fields.value("routes").and_then(|r| r.as_array().cloned());
    extra.splice(0..0, own.unwrap_or_default());
    if !super::valid_name(&name) {
        let reason = "its name is not a valid proxy name (letters, digits, `-`, `_`)";
        return refuse(label, reason.into(), &extra, &mut fields, cx);
    }
    let (mut api, mut notes) = match api(&mut fields, &name, cx) {
        Ok(found) => found,
        Err(reason) => return refuse(label, reason, &extra, &mut fields, cx),
    };
    let declared = extra.len();
    read_routes(&mut api, extra, cx);
    let plugins = fields.value("plugins").unwrap_or_default();
    let plugins = plugins.as_array().cloned().unwrap_or_default();
    cx.plugins_of(&plugins, Scope::Api(name.clone()));
    notes.extend(fields.unread_notes());
    if declared == 0 {
        let remark = "no route reaches it in Kong; no proxy was written";
        return cx.report.add(Entry::translated_with(label, remark));
    }
    if api.routes.is_empty() {
        let reason = "no route of it could be translated, so nothing reaches it";
        return cx.report.add(Entry::not_translated(label, reason));
    }
    cx.report.add(Entry::with_notes(label, notes));
    cx.export.apis.push(api);
}
