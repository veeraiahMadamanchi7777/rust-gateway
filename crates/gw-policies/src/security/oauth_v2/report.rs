//! Reporting an issued token: as the token response, and in the
//! `oauthv2accesstoken.<policy>.*` variables.

use super::config::OAuthConfig;
use super::error_response::no_store;
use super::issue::Issued;
use crate::security::consumer::Consumer;
use gw_core::{Message, MessageContext};
use serde_json::{json, Map, Value};

/// A lifetime in seconds as Apigee reports it: one second short of the
/// configured one ("due to transit time, and a margin of safety").
pub fn shown_seconds(from: i64, to: i64) -> i64 {
    (to - from - 1).max(0) / 1000
}

struct Fields {
    out: Map<String, Value>,
    numbers: bool,
}

impl Fields {
    fn text(&mut self, name: &str, value: impl ToString) {
        self.out.insert(name.to_string(), json!(value.to_string()));
    }

    /// A number of seconds: a string, or a number when RFC compliant.
    fn seconds(&mut self, name: &str, value: i64) {
        let value = if self.numbers {
            json!(value)
        } else {
            json!(value.to_string())
        };
        self.out.insert(name.to_string(), value);
    }
}

fn refresh_fields(fields: &mut Fields, issued: &Issued, now: i64) {
    let Some(refresh) = &issued.refresh else {
        fields.seconds("refresh_token_expires_in", 0);
        return;
    };
    fields.text("refresh_token", &refresh.refresh_token);
    fields.text("refresh_token_status", &refresh.status);
    fields.text("refresh_token_issued_at", refresh.issued_at);
    let left = shown_seconds(now, refresh.expires_at);
    fields.seconds("refresh_token_expires_in", left);
}

/// The fields of the token response.
fn fields(
    issued: &Issued,
    consumer: &Consumer,
    config: &OAuthConfig,
    org: &str,
) -> Map<String, Value> {
    let access = &issued.access;
    let products = consumer.credential.api_products.iter();
    let products: Vec<&str> = products.map(|p| p.apiproduct.as_str()).collect();
    let mut fields = Fields {
        out: Map::new(),
        numbers: config.rfc(),
    };
    fields.text("access_token", &access.access_token);
    fields.text("token_type", &access.token_type);
    fields.seconds(
        "expires_in",
        shown_seconds(access.issued_at, access.expires_at),
    );
    fields.text("issued_at", access.issued_at);
    fields.text("status", &access.status);
    fields.text("scope", &access.scope);
    fields.text("client_id", &access.client_id);
    fields.text("application_name", &consumer.app.app_id);
    fields.text("api_product_list", format!("[{}]", products.join(", ")));
    fields
        .out
        .insert("api_product_list_json".into(), json!(products));
    fields.text("developer.email", &consumer.developer.email);
    fields.text("organization_name", org);
    fields.text("refresh_count", access.refresh_count);
    if !access.end_user.is_empty() {
        fields.text("app_enduser", &access.end_user);
    }
    refresh_fields(&mut fields, issued, access.issued_at);
    // Custom attributes are shown unless configured with display="false".
    let hidden = |name: &String| {
        config
            .attributes
            .iter()
            .any(|a| a.name == *name && !a.display)
    };
    for (name, value) in access.attributes.iter().filter(|(name, _)| !hidden(name)) {
        fields.text(name, value);
    }
    fields.out
}

fn shown(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        other => other.to_string(),
    }
}

/// Set the variables of an issued token and return the response fields.
pub fn set_variables(
    ctx: &mut MessageContext,
    config: &OAuthConfig,
    consumer: &Consumer,
    issued: &Issued,
) -> Map<String, Value> {
    let services = ctx.services();
    let org = services.map(|s| s.organization.clone()).unwrap_or_default();
    let fields = fields(issued, consumer, config, &org);
    for (name, value) in &fields {
        let variable = format!("oauthv2accesstoken.{}.{name}", config.name);
        ctx.set(&variable, shown(value));
    }
    fields
}

/// Report an issued token: as the response, or as flow variables only.
pub fn report(
    ctx: &mut MessageContext,
    config: &OAuthConfig,
    consumer: &Consumer,
    issued: &Issued,
) {
    let fields = set_variables(ctx, config, consumer, issued);
    if config.generate_response {
        let mut response = Message::response(200);
        response.reason = "OK".into();
        response.headers.set("Content-Type", "application/json");
        if config.rfc() {
            no_store(&mut response);
        }
        response.body = Value::Object(fields).to_string().into_bytes();
        ctx.set_response(response);
    }
}
