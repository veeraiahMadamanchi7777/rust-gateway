//! The MuleSoft jumps: one file per policy, one line each in the list
//! below, keyed by the policy's name without Flex's `-flex` ending (the
//! API Manager asset id). Flex and API Manager write the same policy's
//! configuration alike; where they differ, the reader maps the keys, not
//! the jump. A registered jump needs a scenario tagged
//! `@jump-mulesoft-<policy>` (`tests/mulesoft_jumps.rs`).

use crate::jump::Registry;

/// `"policy" => module`: declares the module and registers its `jump`.
macro_rules! jumps {
    ($($policy:literal => $module:ident),* $(,)?) => {
        $(mod $module;)*

        /// Every MuleSoft jump, by policy name.
        pub fn registry() -> Registry {
            Registry::new("mulesoft")$(.add($policy, $module::jump))*
        }
    };
}

mod answer;
mod ip;
mod jwt_claims;
mod nested;
pub(super) mod quota;

jumps! {
    "cors" => cors,
    "ip-allowlist" => ip_allowlist,
    "ip-blocklist" => ip_blocklist,
    "header-injection" => header_injection,
    "header-removal" => header_removal,
    "json-threat-protection" => json_threat_protection,
    "xml-threat-protection" => xml_threat_protection,
    "rate-limiting" => rate_limiting,
    "spike-control" => spike_control,
    "jwt-validation" => jwt_validation,
    "client-id-enforcement" => client_id_enforcement,
    "message-logging" => message_logging,
    "rate-limiting-sla-based" => rate_limiting_sla_based,
    "http-basic-authentication" => http_basic_authentication,
    "http-caching" => http_caching,
}
