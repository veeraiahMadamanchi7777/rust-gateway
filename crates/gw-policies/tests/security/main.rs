//! Security policies, tested at the policy boundary. Expected values come
//! from the Apigee policy reference pages.

#[path = "../common/mod.rs"]
mod common;

mod access_control;
mod basic_authentication;
mod cors;
mod hmac;
mod json_threat_protection;
mod jwt_config;
mod jwt_critical;
mod jwt_decode;
mod jwt_generate;
mod jwt_verify;
mod jwt_verify_times;
mod oauth_generate;
mod oauth_invalidate_jwt;
mod oauth_refresh;
mod oauth_support;
mod oauth_verify;
mod registry;
mod regular_expression_protection;
mod seed;
mod verify_api_key;
mod verify_api_key_products;
mod xml_threat_protection;
mod xml_threat_protection_config;
