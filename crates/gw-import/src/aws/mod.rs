//! The AWS API Gateway kit: exported files only, it never calls AWS.
//! An OpenAPI 3.0 export with the `x-amazon-apigateway-*` extensions per
//! API (`aws apigateway get-export --export-type oas30 --parameters
//! extensions=integrations,authorizers`, or `aws apigatewayv2
//! export-api`), YAML or JSON, to the neutral model; the integrations and
//! authorizers are translated by the jumps in `jumps/`.

mod files;
mod integration;
pub mod jumps;
mod methods;
mod openapi;
mod pattern;
mod uri;

use crate::model::Export;
use crate::report::{Entry, Report};
use serde_json::Value;

/// What the reader has found so far.
#[derive(Default)]
pub(crate) struct Reading {
    pub export: Export,
    pub report: Report,
}

/// An AWS name as a proxy, flow or policy name: letters, digits, `-`
/// and `_`, the rest replaced by `-`.
pub(crate) fn clean(text: &str) -> String {
    let keep = |c: char| c.is_ascii_alphanumeric() || c == '-' || c == '_';
    let mapped: String = text
        .chars()
        .map(|c| if keep(c) { c } else { '-' })
        .collect();
    let parts: Vec<&str> = mapped.split('-').filter(|p| !p.is_empty()).collect();
    parts.join("-")
}

/// The files of one import, read: each recognised by its content.
pub fn read(files: &[(String, Value)]) -> Result<(Export, Report), String> {
    let mut cx = Reading::default();
    let sorted = files::sort(files)?;
    if sorted.apis.is_empty() {
        return Err("no OpenAPI export among the files".into());
    }
    for (file, doc) in &sorted.apis {
        openapi::read(file, doc, &mut cx)?;
    }
    for file in sorted.unknown {
        let reason = "not a file this kit reads (an OpenAPI export, or AWS CLI output)";
        cx.report
            .add(Entry::not_translated(format!("file `{file}`"), reason));
    }
    Ok((cx.export, cx.report))
}
