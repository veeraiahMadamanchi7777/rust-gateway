//! The AWS API Gateway kit: exported files only, it never calls AWS.
//! An OpenAPI 3.0 or Swagger 2.0 export with the `x-amazon-apigateway-*` extensions per
//! API (`aws apigateway get-export --export-type oas30 --parameters
//! extensions=integrations,authorizers`, or `aws apigatewayv2
//! export-api`), YAML or JSON, or the definitions inside CloudFormation
//! and SAM templates (`template.rs`), to the neutral model; the
//! integrations and authorizers are translated by the jumps in `jumps/`.

mod aws_calls;
mod aws_target;
mod cors;
mod domains;
mod extensions;
mod files;
mod function_urls;
mod gateway_responses;
mod integration;
mod intrinsic;
pub mod jumps;
mod keys;
mod lambda;
mod lambda_report;
mod lambda_target;
mod methods;
mod openapi;
mod pattern;
mod plans;
mod security;
mod server;
mod stage_vars;
mod stages;
mod swagger;
mod swagger_params;
mod template;
mod template_props;
mod uri;
mod validators;
mod yaml;

pub use yaml::parse;

use crate::emit::Files;
use crate::model::Export;
use crate::report::{Entry, Report};
use serde_json::Value;
use std::collections::BTreeMap;

/// What the reader has found so far.
#[derive(Default)]
pub(crate) struct Reading {
    pub export: Export,
    pub report: Report,
    /// The APIs of the exports, in file order.
    pub apis: Vec<server::ApiSeen>,
    /// The custom domain names.
    pub domains: Vec<String>,
    /// The usage plans.
    pub plans: Vec<plans::PlanSeen>,
    /// Files written beside the bundles' own (`resources/oas`).
    pub files: Files,
    /// The Lambda function URLs the user gave, by function.
    pub function_urls: BTreeMap<String, String>,
    /// The methods that call AWS and are not translated.
    pub calls: Vec<aws_calls::Call>,
    /// `--lambda-endpoint`.
    pub lambda_endpoint: Option<String>,
    /// The methods that invoke Lambda, signed.
    pub lambdas: Vec<lambda_report::Use>,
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

/// The AWS CLI output that is not read: unknown, or empty.
fn others(sorted: &files::Sorted, cx: &mut Reading) {
    for file in &sorted.unknown {
        let reason = "not a file this kit reads (an OpenAPI export, or AWS CLI output)";
        let label = format!("file `{file}`");
        cx.report.add(Entry::not_translated(label, reason));
    }
    for (name, reason) in &sorted.missing {
        let label = format!("API `{name}`");
        cx.report.add(Entry::not_translated(label, reason.clone()));
    }
    for file in &sorted.empty {
        let label = format!("file `{file}`");
        cx.report
            .add(Entry::translated_with(label, "it lists nothing"));
    }
}

/// Usage plans, then which keys they hold, then the keys.
fn keys_and_plans(sorted: &files::Sorted, cx: &mut Reading) {
    for (_, doc) in &sorted.plans {
        plans::read(doc, cx);
    }
    for (file, doc) in &sorted.plan_keys {
        plans::read_keys(file, doc, cx);
    }
    for (_, doc) in &sorted.keys {
        keys::read(doc, cx);
    }
}

/// The files of one import, read: each recognised by its content. The
/// AWS CLI output comes first, as it changes how the APIs are read.
pub fn read(
    files: &[(String, Value)],
    options: &crate::Options,
) -> Result<(Export, Report, Files), String> {
    let mut cx = Reading {
        lambda_endpoint: options.lambda_endpoint.clone(),
        ..Reading::default()
    };
    let sorted = files::sort(files)?;
    if sorted.apis.is_empty() && sorted.missing.is_empty() {
        return Err("no OpenAPI export among the files".into());
    }
    cx.apis = sorted.apis.iter().map(server::seen).collect();
    for (_, doc) in &sorted.domains {
        domains::read_domains(doc, &mut cx);
    }
    for (file, doc) in &sorted.mappings {
        domains::read_mappings(file, doc, &mut cx);
    }
    for (file, doc) in &sorted.stages {
        stages::read(file, doc, &mut cx);
    }
    keys_and_plans(&sorted, &mut cx);
    cx.function_urls = sorted.function_urls.clone();
    for (index, found) in sorted.apis.iter().enumerate() {
        openapi::read(index, &found.doc, &mut cx);
    }
    lambda_report::report(&mut cx);
    aws_calls::report(&mut cx);
    others(&sorted, &mut cx);
    Ok((cx.export, cx.report, cx.files))
}
