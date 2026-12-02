//! A method with `apiKeyRequired` (the `x-api-key` security scheme) to
//! VerifyAPIKey; when the API's usage plans have a quota, a Quota that
//! takes it from the key's API product, one counter per key and plan
//! across every method; when they have a throttle, a SpikeArrest per key
//! at the product's rate.

use super::super::plans::RATE;
use crate::prelude::*;

const STATUS: &str = "a missing or unknown key gets 401 from VerifyAPIKey; AWS answers 403 \
                      `Forbidden`";
const SPIKE: &str = "the throttle is counted per method, not across the key's calls to the \
                     whole API";

pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    let name = cfg.string("name").unwrap_or("x-api-key".into());
    let place = match cfg.string("in").as_deref() {
        Some("header") | None => "header",
        Some("query") => "queryparam",
        Some(other) => return Err(Skip::because(format!("an API key in `{other}`"))),
    };
    let verify = out.policy(Stage::Auth, "VerifyAPIKey", |p| {
        let reference = format!("request.{place}.{name}");
        p.child("APIKey").attr("ref", reference);
    })
    .name()
    .to_string();
    out.approximated(STATUS);
    if cfg.bool("quota") == Some(true) {
        out.policy(Stage::Traffic, "Quota", |p| {
            p.child("Identifier").attr("ref", "client_id");
            let product = p.child("UseQuotaConfigInAPIProduct");
            product.attr("stepName", &verify);
            let unlimited = product.path("DefaultConfig/Allow");
            unlimited.attr("count", "1000000000");
            product.path("DefaultConfig/Interval").text("1");
            product.path("DefaultConfig/TimeUnit").text("month");
        });
    }
    if cfg.bool("throttle") == Some(true) {
        out.policy(Stage::Traffic, "SpikeArrest", |p| {
            let rate = format!("verifyapikey.{verify}.apiproduct.{RATE}");
            p.child("Rate").attr("ref", rate).text("1000000ps");
            p.child("Identifier").attr("ref", "client_id");
        });
        out.approximated(SPIKE);
    }
    Ok(())
}
