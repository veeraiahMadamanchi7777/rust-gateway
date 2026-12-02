//! The MuleSoft kit: Flex Gateway's local-mode declarative configuration
//! (`flex/`) and API Manager's JSON for an API instance, to the neutral
//! model. Mule applications (XML flows with DataWeave) are not read.
//! Every document of every file is read; Flex documents are known by
//! their `apiVersion`. The policy translations are the jumps in `jumps/`.

mod expr;
mod flex;
mod instance;
pub mod jumps;
mod paths;
mod policies;
mod refusals;
mod rules;

use crate::emit::config::Record;
use crate::model::Export;
use crate::report::Report;
use instance::Instance;
use policies::Raw;
use serde_json::Value;
use std::collections::BTreeSet;

/// What the reader has found so far.
#[derive(Default)]
pub(crate) struct Reading {
    pub instances: Vec<Instance>,
    pub policies: Vec<Raw>,
    pub report: Report,
    pub records: Vec<Record>,
}

impl Reading {
    pub fn has_instance(&self, name: &str) -> bool {
        self.instances.iter().any(|i| i.name == name)
    }
}

fn unique_names(export: &Export) -> Result<(), String> {
    let mut seen = BTreeSet::new();
    for api in &export.apis {
        if !seen.insert(api.name.as_str()) {
            return Err(format!("two proxies would be named `{}`", api.name));
        }
    }
    Ok(())
}

/// The export and the report entries of what was read, from every
/// document of every file: `(file, document)`.
pub fn read(docs: &[(String, Value)]) -> Result<(Export, Report), String> {
    let mut cx = Reading::default();
    let (flex, other): (Vec<_>, Vec<_>) = docs.iter().partition(|(_, d)| flex::is_flex(d));
    if let Some((file, _)) = other.first() {
        return Err(format!(
            "`{file}` holds a document that is neither Flex Gateway configuration \
             (apiVersion gateway.mulesoft.com/...) nor API Manager JSON"
        ));
    }
    let flex: Vec<&Value> = flex.into_iter().map(|(_, d)| d).collect();
    flex::read(&flex, &mut cx);
    if cx.instances.is_empty() {
        return Err("the export holds no API instance".into());
    }
    let raws = std::mem::take(&mut cx.policies);
    let plugins = policies::resolve(raws, &mut cx.instances, &mut cx.report);
    let apis = cx.instances.iter().flat_map(|i| i.apis.clone()).collect();
    let export = Export {
        apis,
        consumers: Vec::new(),
        plugins,
        records: cx.records,
    };
    unique_names(&export)?;
    Ok((export, cx.report))
}
