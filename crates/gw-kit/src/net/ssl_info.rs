//! `<SSLInfo>` of a target endpoint and `sSLInfo` of a target server:
//! read once, resolved per request into the PEM the client connects with.
//! `Enabled`, `ClientAuthEnabled`, `KeyStore`, `KeyAlias` and `TrustStore`
//! are message templates; stores are named directly or as `ref://name`.
//! Shared by the runtime's targets and ServiceCallout.

use gw_core::ports::TlsOptions;
use gw_core::{Element, MessageContext};
use gw_domain::entities::TlsStores;
use gw_expr::Template;
use serde_json::Value;

pub struct SslInfo {
    /// Absent means on for an `https` URL.
    enabled: Option<Template>,
    enforce: bool,
    client_auth: Option<Template>,
    key_store: Option<Template>,
    key_alias: Option<Template>,
    trust_store: Option<Template>,
    ignore_validation_errors: bool,
    ciphers: Vec<String>,
    protocols: Vec<String>,
    common_name: Option<String>,
    wildcard_match: bool,
}

fn template(text: Option<String>) -> Result<Option<Template>, String> {
    let text = text.filter(|t| !t.trim().is_empty());
    let parsed = text.map(|t| Template::parse(t.trim()).map_err(|e| e.to_string()));
    parsed.transpose()
}

fn truthy(text: &str) -> bool {
    text.trim().eq_ignore_ascii_case("true")
}

/// A JSON field as text: Apigee tooling writes booleans bare or quoted.
fn field(body: &Value, name: &str) -> Option<String> {
    match body.get(name)? {
        Value::String(text) => Some(text.clone()),
        Value::Bool(flag) => Some(flag.to_string()),
        _ => None,
    }
}

fn strings(body: &Value, name: &str) -> Vec<String> {
    let items = body.get(name).and_then(Value::as_array);
    let texts = items.into_iter().flatten().filter_map(Value::as_str);
    texts.map(str::to_string).collect()
}

fn list(element: &Element, outer: &str, inner: &str) -> Vec<String> {
    let items = element.child(outer).into_iter();
    let items = items.flat_map(|o| o.children_named(inner));
    items.map(|i| i.text.trim().to_string()).collect()
}

impl SslInfo {
    /// From `<SSLInfo>` in an `<HTTPTargetConnection>`.
    pub fn parse(element: &Element) -> Result<SslInfo, String> {
        let text = |name: &str| element.child_text(name).map(str::to_string);
        let flag = |name: &str| text(name).is_some_and(|t| truthy(&t));
        let info = SslInfo {
            enabled: template(text("Enabled"))?,
            enforce: flag("Enforce"),
            client_auth: template(text("ClientAuthEnabled"))?,
            key_store: template(text("KeyStore"))?,
            key_alias: template(text("KeyAlias"))?,
            trust_store: template(text("TrustStore"))?,
            ignore_validation_errors: flag("IgnoreValidationErrors"),
            ciphers: list(element, "Ciphers", "Cipher"),
            protocols: list(element, "Protocols", "Protocol"),
            common_name: text("CommonName").filter(|n| !n.trim().is_empty()),
            wildcard_match: element
                .child("CommonName")
                .and_then(|c| c.attr("wildcardMatch"))
                .is_some_and(truthy),
        };
        info.checked("<SSLInfo>")
    }

    /// From `sSLInfo` in a target server record.
    pub fn from_json(body: &Value) -> Result<SslInfo, String> {
        let flag = |name: &str| field(body, name).is_some_and(|t| truthy(&t));
        let common = body.get("commonName");
        let common_name = common.and_then(|c| field(c, "value"));
        let wildcard_match = common.and_then(|c| field(c, "wildcardMatch"));
        let info = SslInfo {
            enabled: template(field(body, "enabled"))?,
            enforce: flag("enforce"),
            client_auth: template(field(body, "clientAuthEnabled"))?,
            key_store: template(field(body, "keyStore"))?,
            key_alias: template(field(body, "keyAlias"))?,
            trust_store: template(field(body, "trustStore"))?,
            ignore_validation_errors: flag("ignoreValidationErrors"),
            ciphers: strings(body, "ciphers"),
            protocols: strings(body, "protocols"),
            common_name: common_name.filter(|n| !n.trim().is_empty()),
            wildcard_match: wildcard_match.is_some_and(|t| truthy(&t)),
        };
        info.checked("sSLInfo")
    }

    /// Two-way TLS written as a literal needs its key store and alias.
    fn checked(self, what: &str) -> Result<SslInfo, String> {
        let literal_on = self
            .client_auth
            .as_ref()
            .is_some_and(|t| truthy(t.source()));
        if literal_on && (self.key_store.is_none() || self.key_alias.is_none()) {
            let message = "ClientAuthEnabled is true, so KeyStore and KeyAlias are required";
            return Err(format!("{what}: {message}"));
        }
        Ok(self)
    }

    /// Whether the block is in force; `default` is used when `Enabled`
    /// is absent.
    pub fn enabled(&self, ctx: &MessageContext, default: bool) -> bool {
        let rendered = self.enabled.as_ref().map(|t| t.render(ctx));
        rendered.map_or(default, |text| truthy(&text))
    }

    /// The options for a connection made now, with the stores as they are.
    pub fn resolve(&self, ctx: &MessageContext, stores: &TlsStores) -> Result<TlsOptions, String> {
        let render = |t: &Option<Template>| t.as_ref().map(|t| t.render(ctx));
        let mut options = TlsOptions {
            ignore_validation_errors: self.ignore_validation_errors,
            enforce: self.enforce,
            ciphers: self.ciphers.clone(),
            protocols: self.protocols.clone(),
            common_name: self.common_name.clone(),
            wildcard_match: self.wildcard_match,
            ..TlsOptions::default()
        };
        if let Some(name) = render(&self.trust_store) {
            options.trust_pem = Some(stores.resolve(&name)?.trusted_pem());
        }
        if render(&self.client_auth).is_some_and(|text| truthy(&text)) {
            let store = render(&self.key_store).ok_or("ClientAuthEnabled needs a KeyStore")?;
            let alias = render(&self.key_alias).ok_or("ClientAuthEnabled needs a KeyAlias")?;
            let keystore = stores.resolve(&store)?;
            let missing = || format!("keystore `{}` has no alias `{alias}`", keystore.name);
            let found = keystore.alias(&alias).ok_or_else(missing)?;
            let no_key = || format!("alias `{alias}` has no private key");
            options.client_key_pem = Some(found.key_pem.clone().ok_or_else(no_key)?);
            options.client_cert_pem = Some(found.cert_pem.clone());
        }
        Ok(options)
    }
}
