//! A recorded request as Apigee's `DebugSessionTransaction`: the request
//! message, a point per flow entered and per step (executed, skipped on
//! its condition, or faulted), then the response message.

use gw_runtime::observe::{TraceEvent, TraceKind, Transaction};
use serde_json::{json, Value};

fn debug_info(id: &str, properties: &[(&str, &str)]) -> Value {
    let list: Vec<Value> = properties
        .iter()
        .map(|(n, v)| json!({"name": n, "value": v}))
        .collect();
    json!({"id": id, "results": [{"ActionResult": "DebugInfo", "properties": {"property": list}}]})
}

fn point(event: &TraceEvent) -> Value {
    let (name, stage) = (event.name.as_str(), event.stage.as_str());
    match event.kind {
        TraceKind::FlowEntered => debug_info("FlowInfo", &[("flow", name), ("stage", stage)]),
        TraceKind::StepExecuted => debug_info(
            "Execution",
            &[("stepDefinition-name", name), ("stage", stage)],
        ),
        TraceKind::StepSkipped => debug_info(
            "Condition",
            &[("stepDefinition-name", name), ("result", "false")],
        ),
        TraceKind::StepFaulted => {
            let fault = event.fault.clone().unwrap_or_default();
            json!({"id": "Error", "results": [{"ActionResult": "ErrorMessage", "content": fault,
                   "headers": [], "statusCode": "", "reasonPhrase": "",
                   "properties": {"property": [{"name": "stepDefinition-name", "value": name}]}}]})
        }
    }
}

pub fn transaction(found: &Transaction) -> Value {
    let request = json!({"id": "StateChange", "results": [{"ActionResult": "RequestMessage",
        "uRI": found.uri, "verb": found.verb, "headers": []}]});
    let response = json!({"id": "StateChange", "results": [{"ActionResult": "ResponseMessage",
        "statusCode": found.status.to_string(), "reasonPhrase": "", "headers": []}]});
    let mut points = vec![request];
    points.extend(found.events.iter().map(point));
    points.push(response);
    json!({"completed": true, "point": points})
}
