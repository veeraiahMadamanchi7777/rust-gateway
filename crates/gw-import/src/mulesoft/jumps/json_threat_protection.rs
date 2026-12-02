//! MuleSoft `json-threat-protection` to JSONThreatProtection: each limit
//! has an Apigee element of the same meaning; `-1` (MuleSoft's default)
//! means no limit and writes nothing. A body over a limit is answered
//! 400, as MuleSoft documents (the Apigee policy's fault is 500).

use super::answer;
use crate::prelude::*;

/// MuleSoft's key and the Apigee element.
const LIMITS: &[(&str, &str)] = &[
    ("maxContainerDepth", "ContainerDepth"),
    ("maxStringValueLength", "StringValueLength"),
    ("maxObjectEntryNameLength", "ObjectEntryNameLength"),
    ("maxObjectEntryCount", "ObjectEntryCount"),
    ("maxArrayElementCount", "ArrayElementCount"),
];

pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    let limits: Vec<(&str, i64)> = LIMITS
        .iter()
        .filter_map(|(key, element)| cfg.int(key).filter(|n| *n >= 0).map(|n| (*element, n)))
        .collect();
    let name = out.policy(Stage::Request, "JSONThreatProtection", |p| {
        for (element, limit) in limits {
            p.child(element).text(limit.to_string());
        }
        p.child("Source").text("request");
    })
    .name()
    .to_string();
    let failed = format!("jsonattack.{name}.failed = true");
    answer::status(out, failed, 400, "Bad Request");
    Ok(())
}
