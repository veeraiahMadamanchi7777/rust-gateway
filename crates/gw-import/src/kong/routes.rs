//! Kong routes: a conditional flow each, by path prefix, method and host.

use crate::fields::Fields;
use crate::model::Route;
use crate::report::Entry;
use serde_json::Value;

/// A route, read, with its report notes and its own plugins.
pub struct RouteRead {
    pub route: Route,
    pub id: Option<String>,
    pub notes: Vec<String>,
    pub plugins: Vec<Value>,
}

fn literal(path: &str) -> bool {
    let allowed = |c: char| c.is_ascii_alphanumeric() || "/-_.~".contains(c);
    path.starts_with('/') && path.chars().all(allowed)
}

fn defaults(fields: &mut Fields) {
    fields.covered(&["tags", "created_at", "updated_at", "service"]);
    fields.defaults(&[("strip_path", "true"), ("preserve_host", "false")]);
    fields.defaults(&[("path_handling", "v0")]);
    // It orders routes with regular expression paths, which are not translated.
    fields.covered(&["regex_priority"]);
    fields.defaults(&[("priority", "0")]);
    fields.defaults(&[
        ("request_buffering", "true"),
        ("response_buffering", "true"),
    ]);
}

/// The route's protocols: refused without HTTP and HTTPS, a difference
/// with one of them only. `https_redirect_status_code` is what Kong
/// answers when only the protocol does not match, so it matters then only.
fn protocols(fields: &mut Fields, label: &str) -> Result<Option<String>, Entry> {
    let list = fields.strings("protocols").unwrap_or_default();
    let status = fields.int("https_redirect_status_code").unwrap_or(426);
    let has = |p: &str| list.is_empty() || list.iter().any(|l| l == p);
    match (has("http"), has("https")) {
        (true, true) => Ok(None),
        (false, true) => Ok(Some(format!(
            "Kong takes HTTPS calls only on this route and answers a plain HTTP call with \
             {status}; here it takes both: serve the environment over HTTPS only"
        ))),
        (true, false) => Ok(Some(
            "Kong takes plain HTTP calls only on this route; here it takes HTTPS calls too".into(),
        )),
        (false, false) => {
            let quoted: Vec<String> = list.iter().map(|p| format!("`{p}`")).collect();
            let reason = format!(
                "it takes {} calls only, which this gateway does not serve",
                quoted.join(", ")
            );
            Err(Entry::not_translated(label, reason))
        }
    }
}

/// A route of the expressions router matches by its expression alone.
fn expression(fields: &mut Fields, label: &str) -> Result<(), Entry> {
    match fields.string("expression") {
        Some(expression) => Err(Entry::not_translated(
            label,
            format!(
                "it is a route of Kong's expressions router (`{expression}`), which is not \
                 translated: add a conditional flow for it by hand; until then, its calls go \
                 to whichever translated route takes them, with that route's plugins"
            ),
        )),
        None => Ok(()),
    }
}

fn paths(fields: &mut Fields, label: &str) -> Result<Vec<String>, Entry> {
    let paths = fields.strings("paths").unwrap_or_default();
    if let Some(regex) = paths.iter().find(|p| p.starts_with('~')) {
        let reason = format!(
            "the regular expression path `{regex}` has no Apigee path pattern; \
             add a conditional flow for it by hand"
        );
        return Err(Entry::not_translated(label, reason));
    }
    if let Some(odd) = paths.iter().find(|p| !literal(p)) {
        let reason = format!("the path `{odd}` is not a literal path");
        return Err(Entry::not_translated(label, reason));
    }
    Ok(paths)
}

/// The route's name: its own, or `<service>-route-<n>`.
fn name(fields: &mut Fields, service: &str, index: usize) -> String {
    let own = fields.string("name");
    own.unwrap_or_else(|| format!("{service}-route-{}", index + 1))
}

/// The name a route has or is given, before it is read.
pub fn name_of(value: &Value, service: &str, index: usize) -> String {
    let own = value["name"].as_str().map(str::to_string);
    own.unwrap_or_else(|| format!("{service}-route-{}", index + 1))
}

/// One route of `service`; the `index` names it when it has no name.
pub fn read(value: &Value, service: &str, index: usize) -> Result<RouteRead, Entry> {
    let mut fields = super::meta::entity(value);
    defaults(&mut fields);
    let id = fields.string("id");
    let name = name(&mut fields, service, index);
    let label = format!("route `{name}`");
    expression(&mut fields, &label)?;
    let protocol_note = protocols(&mut fields, &label)?;
    let paths = paths(&mut fields, &label)?;
    let mut methods = fields.strings("methods").unwrap_or_default();
    methods.iter_mut().for_each(|m| *m = m.to_uppercase());
    let hosts = fields.strings("hosts").unwrap_or_default();
    let mut notes: Vec<String> = hosts
        .iter()
        .map(|h| format!("add `{h}` to the environment group's hostnames"))
        .collect();
    notes.extend(protocol_note);
    let plugins = fields.value("plugins").unwrap_or_default();
    let route = Route {
        name,
        paths,
        methods,
        hosts,
        strip_path: fields.bool("strip_path").unwrap_or(true),
        ..Route::default()
    };
    if !fields.problems().is_empty() {
        return Err(Entry::not_translated(label, fields.problems().join("; ")));
    }
    notes.extend(fields.unread_notes());
    let plugins = plugins.as_array().cloned().unwrap_or_default();
    Ok(RouteRead {
        route,
        id,
        notes,
        plugins,
    })
}
