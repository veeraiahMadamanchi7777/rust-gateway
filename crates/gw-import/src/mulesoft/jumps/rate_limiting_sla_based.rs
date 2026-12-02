//! MuleSoft `rate-limiting-sla-based` to VerifyAPIKey and Quota: the
//! client id identifies the application (as in `client-id-enforcement`),
//! and the Quota takes its limit from the API product of the
//! application's SLA tier, counted per application. The reader writes
//! one API product per tier with the tier's limit.

use super::{client_id_enforcement, quota};
use crate::prelude::*;

pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    let expose = cfg.bool("exposeHeaders").unwrap_or(false);
    let distributed = cfg.bool("clusterizable").unwrap_or(true);
    let verify = client_id_enforcement::verify(cfg, out)?;
    let name = out.policy(Stage::Traffic, "Quota", |p| {
        p.attr("type", "flexi");
        p.child("UseQuotaConfigInAPIProduct").attr("stepName", &verify);
        let client = format!("verifyapikey.{verify}.client_id");
        p.child("Identifier").attr("ref", client);
        p.child("Distributed").text(distributed.to_string());
    })
    .name()
    .to_string();
    if expose {
        quota::expose(out, &name);
    }
    Ok(())
}
