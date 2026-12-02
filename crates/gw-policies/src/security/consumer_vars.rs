//! The flow variables VerifyAPIKey and OAuthV2 token verification set
//! about the consumer and the API product that allowed the request.
//!
//! Quota settings for the Quota policy (`UseQuotaConfigInAPIProduct`):
//! `<prefix>apiproduct.developer.quota.{limit,interval,timeunit}` from
//! the product, `<prefix>apiproduct.operation.quota.{...}` when the
//! matched operation has its own quota, and
//! `<prefix>apiproduct.quota.counter`, which names the counter to use.

use super::consumer::Consumer;
use super::product_match::{Authorized, RequestTarget};
use gw_core::MessageContext;
use gw_domain::entities::Attribute;

fn set_all(ctx: &mut MessageContext, prefix: &str, values: &[(&str, &str)]) {
    for (name, value) in values {
        ctx.set(&format!("{prefix}{name}"), *value);
    }
}

fn set_attributes(ctx: &mut MessageContext, prefix: &str, attributes: &[Attribute]) {
    for attribute in attributes {
        ctx.set(
            &format!("{prefix}{}", attribute.name),
            attribute.value.as_str(),
        );
    }
}

/// Variables about the key, the app and the developer. `prefix` is
/// `verifyapikey.<policy>.` for VerifyAPIKey and empty for OAuthV2.
pub fn set_consumer(ctx: &mut MessageContext, prefix: &str, consumer: &Consumer) {
    let Consumer {
        credential,
        app,
        developer,
    } = consumer;
    let values = [
        ("client_id", credential.consumer_key.as_str()),
        ("client_secret", credential.consumer_secret.as_str()),
        ("redirection_uris", app.callback_url.as_str()),
        ("developer.app.id", app.app_id.as_str()),
        ("developer.app.name", app.name.as_str()),
        ("developer.id", developer.developer_id.as_str()),
        ("developer.email", developer.email.as_str()),
        ("developer.firstName", developer.first_name.as_str()),
        ("developer.lastName", developer.last_name.as_str()),
        ("developer.userName", developer.user_name.as_str()),
        ("developer.status", developer.status.as_str()),
        ("app.id", app.app_id.as_str()),
        ("app.name", app.name.as_str()),
        ("app.status", app.status.as_str()),
        ("app.callbackUrl", app.callback_url.as_str()),
        ("app.appFamily", app.app_family.as_str()),
    ];
    set_all(ctx, prefix, &values);
    set_attributes(ctx, &format!("{prefix}developer."), &developer.attributes);
    set_attributes(ctx, &format!("{prefix}app."), &app.attributes);
    if !prefix.is_empty() {
        // App and key attributes also appear directly under the prefix;
        // a key attribute wins over an app attribute of the same name.
        set_attributes(ctx, prefix, &app.attributes);
        set_attributes(ctx, prefix, &credential.attributes);
        // Variables analytics reads, whatever the policy is called.
        let analytics = [values[0], values[4], values[5], values[6]];
        set_all(ctx, "", &analytics);
    }
}

/// The counter-scope suffix of a product-wide counter: one counter for
/// every operation of the product, whichever proxy serves it.
pub const PRODUCT_WIDE: &str = "|product";

/// Variables about the product, including its quota settings.
pub fn set_product(
    ctx: &mut MessageContext,
    prefix: &str,
    client_id: &str,
    target: &RequestTarget,
    authorized: &Authorized,
) {
    let product = &authorized.product;
    let name = product.name.as_str();
    ctx.set(&format!("{prefix}apiproduct.name"), name);
    ctx.set("apiproduct.name", name);
    set_attributes(ctx, &format!("{prefix}apiproduct."), &product.attributes);
    let quota = |ctx: &mut MessageContext, level: &str, fields: [&str; 3]| {
        let names = ["limit", "interval", "timeunit"];
        for (field, value) in names.iter().zip(fields).filter(|(_, v)| !v.is_empty()) {
            ctx.set(&format!("{prefix}apiproduct.{level}.quota.{field}"), value);
        }
    };
    let fields = [
        &product.quota,
        &product.quota_interval,
        &product.quota_time_unit,
    ];
    quota(ctx, "developer", fields.map(String::as_str));
    let own = authorized.operation_config().and_then(|c| c.quota.as_ref());
    if let Some(own) = own {
        quota(
            ctx,
            "operation",
            [&own.limit, &own.interval, &own.time_unit].map(String::as_str),
        );
    }
    // One counter per app and product, split further by operation or
    // proxy as `quotaCounterScope` asks.
    let split = match (
        authorized.operation,
        own,
        product.quota_counter_scope.as_str(),
    ) {
        (Some(index), Some(_), _) => format!("|op{index}"),
        (_, _, "PRODUCT") => PRODUCT_WIDE.to_string(),
        (_, _, "PROXY") => format!("|proxy:{}", target.proxy),
        (Some(index), None, _) => format!("|op{index}"),
        (None, _, _) => String::new(),
    };
    let counter = format!("{client_id}|{name}{split}");
    ctx.set(&format!("{prefix}apiproduct.quota.counter"), counter);
}
