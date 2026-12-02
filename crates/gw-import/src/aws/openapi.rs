//! One OpenAPI export: one API proxy, named after `info.title`, served
//! under the base path of the export's server URL (`/prod` for a REST
//! API stage, `/` for an HTTP API's `$default` stage).

use super::{clean, methods, Reading};
use crate::fields::Fields;
use crate::model::{Api, Destination, Route, Upstream};
use crate::report::Entry;
use serde_json::Value;

/// What the server URL says: the base path.
struct Server {
    base_path: String,
}

/// `https://<id>.execute-api.<region>.amazonaws.com/{basePath}` with the
/// variable's default, or any URL's path.
fn server(fields: &mut Fields) -> Server {
    let first = fields.value("servers").and_then(|s| s.get(0).cloned());
    let first = first.unwrap_or_default();
    let url = first["url"].as_str().unwrap_or_default();
    let default = first["variables"]["basePath"]["default"].as_str();
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    let (_, path) = rest.split_once('/').unwrap_or((rest, ""));
    let path = path.replace("{basePath}", default.unwrap_or_default());
    let path = format!("/{}", path.trim_matches('/'));
    Server { base_path: path }
}

fn name(fields: &mut Fields, file: &str) -> String {
    let info = fields.value("info").unwrap_or_default();
    let title = info["title"].as_str().unwrap_or_default();
    let stem = file.rsplit_once('.').map_or(file, |(stem, _)| stem);
    match clean(title).is_empty() {
        true => clean(stem),
        false => clean(title),
    }
}

/// The API's upstream: every route has a URL of its own, or answers
/// itself; the first URL stands for the API.
fn upstream(routes: &[Route]) -> Upstream {
    let own = routes.iter().find_map(|r| match &r.destination {
        Destination::Url(url) => Some(url.clone()),
        _ => None,
    });
    Upstream::Url(own.unwrap_or_else(|| "https://localhost".into()))
}

/// How the export differs, whatever its methods do: calls no method
/// matches.
const NO_ROUTE: &str = "a call no method matches gets 404 `no Route matched with those \
                        values`; AWS answers 403 `Missing Authentication Token` (REST) or 404 \
                        `Not Found` (HTTP API)";

/// Read one export into an API of the export.
pub fn read(file: &str, doc: &Value, cx: &mut Reading) -> Result<(), String> {
    let mut fields = Fields::new(doc);
    fields.covered(&[
        "openapi",
        "tags",
        "x-amazon-apigateway-importexport-version",
    ]);
    let name = name(&mut fields, file);
    let server = server(&mut fields);
    let label = format!("API `{name}`");
    let paths = fields.value("paths").unwrap_or_default();
    let routes = methods::read(&name, &server.base_path, &paths, cx);
    let mut notes = vec![NO_ROUTE.to_string()];
    notes.extend(fields.unread_notes());
    if routes.is_empty() {
        let reason = "none of its methods could be translated, so nothing reaches it";
        cx.report.add(Entry::not_translated(label, reason));
        return Ok(());
    }
    cx.report.add(Entry::with_notes(label, notes));
    cx.export.apis.push(Api {
        name,
        upstream: upstream(&routes),
        routes,
        properties: Vec::new(),
    });
    Ok(())
}
