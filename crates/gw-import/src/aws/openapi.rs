//! One OpenAPI export: one API proxy, named after `info.title`, served
//! under the base path of the export's server URL (`/prod` for a REST
//! API stage, `/` for an HTTP API's `$default` stage).

use super::{methods, Reading};
use crate::fields::Fields;
use crate::model::{Api, Destination, Route, Upstream};
use crate::report::Entry;
use serde_json::Value;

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

/// The export's fields, with those read elsewhere or that change
/// nothing marked.
fn fields_of(doc: &Value) -> Fields {
    let mut fields = Fields::new(doc);
    fields.covered(&[
        "openapi",
        "tags",
        "info",
        "servers",
        "security",
        "components",
        "externalDocs",
    ]);
    fields.defaults(&[("x-amazon-apigateway-api-key-source", "HEADER")]);
    fields.covered(&["x-amazon-apigateway-importexport-version"]);
    fields
}

/// Read the export of `cx.apis[index]` into an API of the export.
pub fn read(index: usize, doc: &Value, cx: &mut Reading) {
    let mut fields = fields_of(doc);
    let seen = cx.apis[index].clone();
    let name = seen.name.clone();
    let label = format!("API `{name}`");
    let paths = fields.value("paths").unwrap_or_default();
    let (routes, methods) = methods::read(&seen, &paths, cx);
    let calls = super::aws_calls::summary(cx, &name, methods);
    if !routes.is_empty() {
        super::extensions::read(&name, &mut fields, cx);
    }
    let mut notes = vec![NO_ROUTE.to_string()];
    notes.extend(seen.notes.iter().cloned());
    notes.extend(fields.unread_notes());
    notes.extend(calls.clone());
    if routes.is_empty() {
        let reason = "none of its methods could be translated, so nothing reaches it";
        let reasons = std::iter::once(reason.to_string()).chain(calls);
        let entry = Entry::not_translated(label, reasons.collect::<Vec<_>>().join("; "));
        return cx.report.add(entry);
    }
    cx.report.add(Entry::with_notes(label, notes));
    if seen.validators.as_object().is_some_and(|v| !v.is_empty()) {
        let path = super::validators::path(&name);
        cx.files.insert(path, super::validators::document(doc));
    }
    cx.export.apis.push(Api {
        name,
        upstream: upstream(&routes),
        routes,
        properties: Vec::new(),
    });
}
