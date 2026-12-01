//! How developers, apps and keys are shown: Apigee's JSON, where `int64`
//! fields (`createdAt`, `lastModifiedAt`, `issuedAt`, `expiresAt`) are
//! strings, as Google APIs write them. The records keep numbers.

use gw_domain::entities::{App, Credential, Developer};
use serde_json::{json, Value};

const TIMES: [&str; 4] = ["createdAt", "lastModifiedAt", "issuedAt", "expiresAt"];

fn stringify(value: &mut Value) {
    let Some(object) = value.as_object_mut() else {
        return;
    };
    for field in TIMES {
        if let Some(number @ Value::Number(_)) = object.get_mut(field) {
            *number = json!(number.to_string());
        }
    }
}

pub fn credential(credential: &Credential) -> Value {
    let mut shown = json!(credential);
    stringify(&mut shown);
    shown
}

pub fn app(app: &App) -> Value {
    let mut shown = json!(app);
    stringify(&mut shown);
    let credentials: Vec<Value> = app.credentials.iter().map(credential).collect();
    shown["credentials"] = json!(credentials);
    shown
}

pub fn developer(developer: &Developer) -> Value {
    let mut shown = json!(developer);
    stringify(&mut shown);
    shown
}
