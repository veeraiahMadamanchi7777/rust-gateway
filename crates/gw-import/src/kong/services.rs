//! Kong services: one API proxy each, with the service's routes and its
//! upstream (a URL, or an upstream's targets).

use super::url::Url;
use super::{routes, Reading};
use crate::fields::Fields;
use crate::model::{Api, Scope, Upstream};
use crate::report::Entry;
use serde_json::Value;

fn defaults(fields: &mut Fields) {
    fields.covered(&["id", "tags", "created_at", "updated_at"]);
    fields.defaults(&[("retries", "5"), ("write_timeout", "60000")]);
    fields.defaults(&[("enabled", "true"), ("tls_verify_depth", "null")]);
}

/// The service's URL, from `url` or from its parts.
fn url(fields: &mut Fields) -> Result<Url, String> {
    if let Some(text) = fields.string("url") {
        return Url::parse(&text).ok_or(format!("`{text}` is not an http(s) URL"));
    }
    let host = fields
        .string("host")
        .ok_or("it has no `url` and no `host`")?;
    let scheme = fields.string("protocol").unwrap_or("http".into());
    let port = fields.int("port").and_then(|p| u16::try_from(p).ok());
    let path = fields.string("path").unwrap_or_default();
    let text = Url {
        scheme,
        host,
        port,
        path,
    }
    .text();
    Url::parse(&text).ok_or(format!("`{text}` is not an http(s) URL"))
}

fn upstream(url: &Url, cx: &mut Reading, notes: &mut Vec<String>) -> Upstream {
    let Some(found) = cx.upstreams.get(&url.host) else {
        return Upstream::Url(url.text());
    };
    cx.used_upstreams.insert(url.host.clone());
    let mut servers = found.servers.clone();
    servers.tls = url.scheme == "https";
    servers.path = if url.path.is_empty() {
        "/".into()
    } else {
        url.path.clone()
    };
    if url.port.is_some() {
        notes.push("the service port is ignored: the upstream's targets name theirs".into());
    }
    Upstream::Servers(servers)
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
            Err(entry) => cx.report.add(entry),
        }
    }
}

fn api(fields: &mut Fields, name: &str, cx: &mut Reading) -> Result<(Api, Vec<String>), String> {
    let url = url(fields)?;
    let mut notes = Vec::new();
    let upstream = upstream(&url, cx, &mut notes);
    let api = Api {
        name: name.to_string(),
        routes: Vec::new(),
        upstream,
        properties: properties(fields),
    };
    Ok((api, notes))
}

/// One service, with the routes declared apart from it.
pub fn read(value: &Value, mut extra: Vec<Value>, cx: &mut Reading) {
    let mut fields = super::meta::entity(value);
    defaults(&mut fields);
    fields.covered(&["id"]);
    let name = fields.string("name").unwrap_or_default();
    let label = format!("service `{name}`");
    if !super::valid_name(&name) {
        let reason = "its name is not a valid proxy name (letters, digits, `-`, `_`)";
        return cx.report.add(Entry::not_translated(label, reason));
    }
    if fields.bool("enabled") == Some(false) {
        return cx.report.add(Entry::translated_with(
            label,
            "disabled in Kong; nothing was written",
        ));
    }
    let (mut api, mut notes) = match api(&mut fields, &name, cx) {
        Ok(found) => found,
        Err(reason) => return cx.report.add(Entry::not_translated(label, reason)),
    };
    let own = fields.value("routes").and_then(|r| r.as_array().cloned());
    extra.splice(0..0, own.unwrap_or_default());
    let declared = extra.len();
    read_routes(&mut api, extra, cx);
    let plugins = fields.value("plugins").unwrap_or_default();
    cx.plugins_of(
        plugins.as_array().map_or(&[], Vec::as_slice),
        Scope::Api(name.clone()),
    );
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
