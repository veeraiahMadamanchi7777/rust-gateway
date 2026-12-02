//! `rust-gateway import`: another gateway's export to Apigee bundles,
//! the Apigee Maven config plugin's files and a report
//! (`docs/design/MIGRATION-KITS.md`).
//!
//! A reader per source turns the export into the neutral [`model`];
//! translating its plugins is the job of small jumps ([`jump`]); the core
//! places their policies ([`place`]) and writes everything ([`emit`],
//! [`report`]).

pub mod emit;
pub mod fields;
pub mod generic;
pub mod kong;
pub mod model;
pub mod node;
pub mod place;
pub mod report;

use emit::Files;
use place::Placement;
use report::Report;
use serde_json::Value;
use std::path::Path;

/// The kinds of export `import` reads.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Generic,
    Kong,
}

impl Kind {
    pub fn title(self) -> &'static str {
        match self {
            Kind::Generic => "generic",
            Kind::Kong => "Kong",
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

/// Translate the export in `text`; `file` names it in the report.
pub fn import(kind: Kind, text: &str, file: &str, env: &str) -> Result<Import, String> {
    let doc = parse(text)?;
    let (export, mut report) = match kind {
        Kind::Generic => generic::read(&doc)?,
        Kind::Kong => kong::read(&doc)?,
    };
    for plugin in &export.plugins {
        let reason = format!("no translation for the `{}` plugin", plugin.name);
        report.add(report::Entry::not_translated(&plugin.label, reason));
    }
    report.source = format!("{} export `{file}`", kind.title());
    let placement = Placement::default();
    let source = report.source.clone();
    let emitted = emit::emit(&export, &placement, Vec::new(), &source, env);
    Ok(Import {
        files: emitted.files,
        report,
        bundles: emitted.bundles,
    })
}
