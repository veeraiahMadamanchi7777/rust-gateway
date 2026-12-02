//! The AWS jumps: one file per integration type, authorizer or feature,
//! one line each in the list below. A registered jump needs a scenario
//! tagged `@jump-aws-<name>` (`tests/jumps.rs` fails otherwise).

mod lambda_invoke;
mod params;
mod responses;
mod templates;
mod verify_jwt;

use crate::jump::Registry;

/// `"name" => module`: declares the module and registers its `jump`.
macro_rules! jumps {
    ($($name:literal => $module:ident),* $(,)?) => {
        $(mod $module;)*

        /// Every AWS jump, by name.
        pub fn registry() -> Registry {
            Registry::new("aws")$(.add($name, $module::jump))*
        }
    };
}

jumps! {
    "http_proxy" => http_proxy,
    "http" => http,
    "mock" => mock,
    "api-key" => api_key,
    "jwt" => jwt,
    "cognito_user_pools" => cognito,
    "cors" => cors,
    "gateway-response" => gateway_response,
    "request-validator" => request_validator,
    "aws_proxy" => aws_proxy,
}
