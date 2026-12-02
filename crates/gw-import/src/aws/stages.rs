//! Stages (`aws apigateway get-stages`, `aws apigatewayv2 get-stages`):
//! each becomes an environment of the same name, its variables the key
//! value map `stage-variables` of that environment. The export's own
//! stage also gives the values its integration URIs use.

use super::server::owner;
use super::{clean, files::items, Reading};
use crate::emit::config::Record;
use crate::fields::Fields;
use crate::report::Entry;
use serde_json::Value;
use std::collections::BTreeMap;

/// The key value map a stage's variables go to.
pub const STAGE_VARIABLES: &str = "stage-variables";

fn defaults(fields: &mut Fields) {
    let identity = [
        "deploymentId",
        "description",
        "createdDate",
        "lastUpdatedDate",
    ];
    fields.covered(&identity);
    let v2 = [
        "DeploymentId",
        "Description",
        "CreatedDate",
        "LastUpdatedDate",
    ];
    fields.covered(&v2);
    fields.covered(&["cacheClusterStatus", "tags", "Tags", "ApiGatewayManaged"]);
    fields.covered(&["AutoDeploy", "LastDeploymentStatusMessage"]);
    fields.defaults(&[
        ("cacheClusterEnabled", "false"),
        ("tracingEnabled", "false"),
    ]);
    fields.defaults(&[("methodSettings", "{}"), ("RouteSettings", "{}")]);
}

fn variables(fields: &mut Fields) -> BTreeMap<String, String> {
    let found = fields
        .value("variables")
        .or_else(|| fields.value("StageVariables"));
    let pairs = found.unwrap_or_default();
    let text = |v: &Value| v.as_str().map_or(v.to_string(), str::to_string);
    let pairs = pairs.as_object().into_iter().flatten();
    pairs.map(|(k, v)| (k.clone(), text(v))).collect()
}

/// One stage of the API `cx.apis[api]`.
fn stage(item: &Value, api: usize, cx: &mut Reading) {
    let mut fields = Fields::new(item);
    defaults(&mut fields);
    let name = fields
        .string("stageName")
        .or_else(|| fields.string("StageName"));
    let name = name.unwrap_or_default();
    let env = clean(&name);
    let variables = variables(&mut fields);
    let seen = &mut cx.apis[api];
    let label = format!("stage `{name}` (API `{}`)", seen.name);
    if seen.stage.as_deref() == Some(name.as_str()) {
        seen.variables = variables.clone();
    }
    if !variables.is_empty() {
        let entries = variables.into_iter().collect();
        let record = Record::EnvKvm(env.clone(), STAGE_VARIABLES.into(), entries);
        cx.export.records.push(record);
    }
    let notes = fields.unread_notes();
    let remark = format!("becomes the environment `{env}`; deploy the proxy there");
    let entry = match notes.is_empty() {
        true => Entry::translated_with(label, remark),
        false => Entry::with_notes(label, [vec![remark], notes].concat()),
    };
    cx.report.add(entry);
}

/// The stages of one `get-stages` output; the API is the one its file
/// name names, or the only one.
pub fn read(file: &str, doc: &Value, cx: &mut Reading) {
    let Some(api) = owner(file, &cx.apis) else {
        let reason = "the file name names no API of the import (by id or name), so its stages \
                      belong to no API";
        return cx
            .report
            .add(Entry::not_translated(format!("file `{file}`"), reason));
    };
    for item in items(doc) {
        stage(&item, api, cx);
    }
}
