//! The Kong jumps: one file per plugin, one line each in the list below.
//! A registered jump needs a scenario tagged `@jump-kong-<plugin>`
//! (`tests/jumps.rs` fails otherwise).

use crate::jump::Registry;

mod literal;
mod transform_values;

/// `"plugin" => module`: declares the module and registers its `jump`.
macro_rules! jumps {
    ($($plugin:literal => $module:ident),* $(,)?) => {
        $(mod $module;)*

        /// Every Kong jump, by plugin name.
        pub fn registry() -> Registry {
            Registry::new("kong")$(.add($plugin, $module::jump))*
        }
    };
}

jumps! {
    "acl" => acl,
    "correlation-id" => correlation_id,
    "cors" => cors,
    "datadog" => datadog,
    "ip-restriction" => ip_restriction,
    "key-auth" => key_auth,
    "opentelemetry" => opentelemetry,
    "rate-limiting" => rate_limiting,
    "rate-limiting-advanced" => rate_limiting_advanced,
    "pre-function" => pre_function,
    "post-function" => post_function,
    "prometheus" => prometheus,
    "request-termination" => request_termination,
    "request-transformer" => request_transformer,
    "zipkin" => zipkin,
}
