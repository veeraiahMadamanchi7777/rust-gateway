//! Apigee answers some writes (env groups and their attachments) with a
//! long-running `Operation`. Here every write is done when it returns, so
//! the operation comes back finished, carrying the resource.

use crate::ids;
use serde_json::{json, Value};

pub fn finished(org: &str, verb: &str, target: &str, resource: Value) -> Value {
    json!({
        "name": format!("organizations/{org}/operations/{}", ids::uuid()),
        "metadata": {
            "@type": "type.googleapis.com/google.cloud.apigee.v1.OperationMetadata",
            "operationType": verb,
            "targetResourceName": target,
            "state": "FINISHED",
        },
        "done": true,
        "response": resource,
    })
}
