//! `rust-gateway import`: another gateway's export to Apigee bundles,
//! the Apigee Maven config plugin's files and a report
//! (`docs/design/MIGRATION-KITS.md`).
//!
//! A reader per source turns the export into the neutral [`model`];
//! translating its plugins is the job of small jumps ([`jump`]); the core
//! places their policies ([`place`]) and writes everything ([`emit`],
//! [`report`]).

pub mod aws;
pub mod emit;
pub mod fields;
pub mod generic;
pub mod jump;
pub mod kong;
pub mod model;
pub mod mulesoft;
pub mod node;
mod options;
pub mod out;
pub mod place;
mod place_fault;
pub mod prelude;
pub mod report;
pub mod translate;

pub use options::Options;

use emit::Files;
use jump::Registry;
use model::{Export, Plugin, Scope};
use report::{Entry, Report};
use serde_json::Value;
use std::path::Path;

/// The kinds of export `import` reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Generic,
    Kong,
    Mulesoft,
    Aws,
}

impl Kind {
    /// The jumps of this kind of export.
    pub fn registry(self) -> Registry {
        match self {
            Kind::Generic => Registry::new("generic"),
            Kind::Kong => kong::jumps::registry(),
            Kind::Mulesoft => mulesoft::jumps::registry(),
            Kind::Aws => aws::jumps::registry(),
        }
    }

    pub fn title(self) -> &'static str {
        match self {
            Kind::Generic => "generic",
            Kind::Kong => "Kong",
            Kind::Mulesoft => "MuleSoft",
            Kind::Aws => "AWS API Gateway",
        }
    }
}

/// The outcome of an import, before it is written.
#[derive(Debug, Clone)]
pub struct Import {
    /// Every file under the output directory but `REPORT.md`.
    pub files: Files,
    pub report: Report,
    /// The bundle directories, shared flows first.
    pub bundles: Vec<String>,
}

impl Import {
    /// Write the files and `REPORT.md` under `out`.
    pub fn write(&self, out: &Path) -> std::io::Result<()> {
        for (path, text) in &self.files {
            let file = out.join(path);
            std::fs::create_dir_all(file.parent().expect("a file has a parent"))?;
            std::fs::write(file, text)?;
        }
        std::fs::create_dir_all(out)?;
        std::fs::write(out.join("REPORT.md"), self.report.to_string())
    }
}

/// Parse YAML or JSON.
fn parse(text: &str) -> Result<Value, String> {
    serde_yaml_ng::from_str(text).map_err(|e| format!("the export is not YAML or JSON: {e}"))
}

/// The plugins whose API and route were translated; the others are
/// reported as not translated.
fn reachable(export: &Export, report: &mut Report) -> Vec<Plugin> {
    let route_of = |api: &str, route: &str| {
        let found = export.apis.iter().find(|a| a.name == api);
        found.is_some_and(|a| a.routes.iter().any(|r| r.name == route))
    };
    let placed = |plugin: &Plugin| match &plugin.scope {
        Scope::Global => true,
        Scope::Api(api) => export.apis.iter().any(|a| a.name == *api),
        Scope::Route(api, route) => route_of(api, route),
    };
    let (kept, dropped): (Vec<Plugin>, Vec<Plugin>) =
        export.plugins.iter().cloned().partition(placed);
    for plugin in dropped {
        let reason = "the service or route it belongs to was not translated";
        report.add(Entry::not_translated(plugin.label, reason));
    }
    kept
}

/// Every document of each file (a YAML stream may hold several), with
/// the file's name.
fn documents(files: &[(String, String)]) -> Result<Vec<(String, Value)>, String> {
    use serde::Deserialize;
    let mut found = Vec::new();
    for (file, text) in files {
        for doc in serde_yaml_ng::Deserializer::from_str(text) {
            let value = Value::deserialize(doc)
                .map_err(|e| format!("`{file}` is not YAML or JSON: {e}"))?;
            if !value.is_null() {
                found.push((file.clone(), value));
            }
        }
    }
    Ok(found)
}

/// The export read, and the files the reader writes itself (AWS: the
/// definitions request validators check, under `resources/oas`).
fn read(kind: Kind, files: &[(String, String)], options: &Options) -> Result<Read, String> {
    if kind == Kind::Mulesoft {
        let (export, report) = mulesoft::read(&documents(files)?)?;
        return Ok((export, report, Files::new()));
    }
    if kind == Kind::Aws {
        let docs = files
            .iter()
            .map(|(name, text)| Ok((name.clone(), aws::parse(text)?)));
        return aws::read(&docs.collect::<Result<Vec<_>, String>>()?, options);
    }
    let [(_, text)] = files else {
        return Err(format!("a {} export is one file", kind.title()));
    };
    let doc = parse(text)?;
    let (export, report) = match kind {
        Kind::Generic => generic::read(&doc)?,
        _ => kong::read(&doc)?,
    };
    Ok((export, report, Files::new()))
}

/// Translate the export in `text`; `file` names it in the report.
pub fn import(kind: Kind, text: &str, file: &str, env: &str) -> Result<Import, String> {
    let files = [(file.to_string(), text.to_string())];
    import_files(kind, &files, env, &Options::default())
}

type Read = (Export, Report, Files);

/// Translate an export of several files, `(name, text)` each.
pub fn import_files(
    kind: Kind,
    files: &[(String, String)],
    env: &str,
    options: &Options,
) -> Result<Import, String> {
    let (mut export, mut report, extra) = read(kind, files, options)?;
    let names: Vec<String> = files.iter().map(|(name, _)| format!("`{name}`")).collect();
    report.source = format!("{} export {}", kind.title(), names.join(", "));
    let plugins = reachable(&export, &mut report);
    let outcome = translate::translate(&kind.registry(), plugins, &mut report);
    let placement = place::place(&outcome.translated, &export.apis);
    let source = report.source.clone();
    let mut records = std::mem::take(&mut export.records);
    records.extend(outcome.records);
    let mut emitted = emit::emit(&export, &placement, records, &source, env);
    report.secrets += emitted.secrets;
    let bundled = |path: &String| {
        emitted
            .bundles
            .iter()
            .any(|b| path.starts_with(&format!("{b}/")))
    };
    let extra: Files = extra
        .into_iter()
        .filter(|(path, _)| bundled(path))
        .collect();
    emitted.files.extend(extra);
    Ok(Import {
        files: emitted.files,
        report,
        bundles: emitted.bundles,
    })
}
