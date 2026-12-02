//! MuleSoft `xml-threat-protection` to XMLThreatProtection: each limit
//! has an Apigee element of the same meaning; `-1` (MuleSoft's default)
//! means no limit and writes nothing. A body over a limit is answered
//! 400, as MuleSoft documents (the Apigee policy's fault is 500).

use super::answer;
use crate::prelude::*;

/// MuleSoft's key and the Apigee element's path.
const LIMITS: &[(&str, &str)] = &[
    ("maxNodeDepth", "StructureLimits/NodeDepth"),
    ("maxAttributeCountPerElement", "StructureLimits/AttributeCountPerElement"),
    ("maxChildCount", "StructureLimits/ChildCount"),
    ("maxTextLength", "ValueLimits/Text"),
    ("maxAttributeLength", "ValueLimits/Attribute"),
    ("maxCommentLength", "ValueLimits/Comment"),
];

pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    let limits: Vec<(&str, i64)> = LIMITS
        .iter()
        .filter_map(|(key, path)| cfg.int(key).filter(|n| *n >= 0).map(|n| (*path, n)))
        .collect();
    let name = out.policy(Stage::Request, "XMLThreatProtection", |p| {
        for (path, limit) in limits {
            p.path(path).text(limit.to_string());
        }
        p.child("Source").text("request");
    })
    .name()
    .to_string();
    let failed = format!("xmlattack.{name}.failed = true");
    answer::status(out, failed, 400, "Bad Request");
    Ok(())
}
