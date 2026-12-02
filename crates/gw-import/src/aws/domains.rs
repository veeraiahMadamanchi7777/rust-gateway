//! Custom domain names (`get-domain-names`) and their base path mappings
//! (`get-base-path-mappings`, `apigatewayv2 get-api-mappings`): a
//! mapping of the export's API and stage gives the proxy its base path;
//! the domain name is a hostname of the environment group.

use super::files::items;
use super::Reading;
use crate::report::Entry;
use serde_json::Value;

/// The text of the first of `keys` that `item` has.
fn text(item: &Value, keys: &[&str]) -> String {
    let found = keys.iter().find_map(|k| item.get(*k)?.as_str());
    found.unwrap_or_default().to_string()
}

/// The domain names of one `get-domain-names` output.
pub fn read_domains(doc: &Value, cx: &mut Reading) {
    for item in items(doc) {
        let name = text(&item, &["domainName", "DomainName"]);
        let label = format!("domain name `{name}`");
        let mut notes = vec![format!(
            "add `{name}` to the hostnames of the environment group that holds its mappings' \
             environments, with a certificate for it (the one in AWS Certificate Manager stays \
             there)"
        )];
        if item.get("mutualTlsAuthentication").is_some() {
            let reason = "mutual TLS on the domain is not translated (plan item G4)";
            notes.push(reason.into());
            cx.report
                .add(Entry::not_translated(label, notes.join("; ")));
        } else {
            cx.report.add(Entry::with_notes(label, notes));
        }
        cx.domains.push(name);
    }
}

/// The domain a mapping file belongs to: the one its name contains, or
/// the only one.
fn domain_of(file: &str, domains: &[String]) -> Option<String> {
    let named: Vec<&String> = domains
        .iter()
        .filter(|d| file.contains(d.as_str()))
        .collect();
    match (named.as_slice(), domains) {
        ([one], _) => Some(one.to_string()),
        (_, [only]) => Some(only.clone()),
        _ => None,
    }
}

/// One mapping: the base path of the API it maps, when the import has
/// that API at that stage.
fn mapping(domain: &str, item: &Value, cx: &mut Reading) {
    let key = text(item, &["basePath", "ApiMappingKey"]);
    let key = if key == "(none)" { String::new() } else { key };
    let id = text(item, &["restApiId", "ApiId"]);
    let stage = text(item, &["stage", "Stage"]);
    let label = format!("base path mapping `{domain}/{key}`");
    let api = cx
        .apis
        .iter_mut()
        .find(|a| a.id.as_deref() == Some(id.as_str()));
    let remark = match api {
        None => format!("it maps the API `{id}`, which is not in the import; nothing was written"),
        Some(api) if api.stage.as_deref().is_some_and(|s| s != stage) => format!(
            "it maps stage `{stage}`; the export of `{}` is of stage `{}`, whose base path stays",
            api.name,
            api.stage.as_deref().unwrap_or_default()
        ),
        Some(api) => {
            api.base_path = format!("/{}", key.trim_matches('/'));
            format!("API `{}` is served at `{}`", api.name, api.base_path)
        }
    };
    cx.report.add(Entry::translated_with(label, remark));
}

/// The mappings of one base path mapping output.
pub fn read_mappings(file: &str, doc: &Value, cx: &mut Reading) {
    let Some(domain) = domain_of(file, &cx.domains) else {
        let reason = "its file name names no domain name of the import (add the \
                      `get-domain-names` output, or name the file after the domain)";
        let label = format!("file `{file}`");
        return cx.report.add(Entry::not_translated(label, reason));
    };
    for item in items(doc) {
        mapping(&domain, &item, cx);
    }
}
