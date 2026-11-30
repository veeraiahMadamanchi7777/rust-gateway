//! CORS: answers preflight requests and decides the CORS headers of
//! actual responses.
//!
//! In the request flow the policy records its decision in the
//! `cross_origin_resource_sharing.*` variables; a preflight is answered at
//! once (`gw_kit::SKIP_TO_RESPONSE`). The response headers of an actual
//! request are added by [`apply_response_headers`], which the policy runs
//! when it executes in the response flow and which the runtime may call
//! just before a response is sent.

mod config;
mod decision;

use async_trait::async_trait;
use config::CorsConfig;
use decision::Decision;
use gw_core::{ConfigError, Fault, Message, MessageContext, Policy, PolicyDef, Variables};
use gw_expr::Template;
use gw_kit::{variable_text, SKIP_TO_RESPONSE};
use std::sync::Arc;

gw_kit::fault_catalog! { "steps.cors" =>
    UNRESOLVED_VARIABLE: UnresolvedVariable, 500, "CORS[{0}]: unable to resolve variable {1}";
}

pub(super) const VARS: &str = "cross_origin_resource_sharing";

struct Cors(CorsConfig);

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    Ok(Arc::new(Cors(config::read(def)?)))
}

pub(super) fn listed(list: &str, item: &str) -> bool {
    list.split(',')
        .map(str::trim)
        .any(|entry| entry == "*" || entry.eq_ignore_ascii_case(item))
}

/// Add the CORS headers decided in the request flow to the response.
pub fn apply_response_headers(ctx: &mut MessageContext) {
    let var = |name: &str| variable_text(ctx, &format!("{VARS}.{name}"));
    let Some(origin) = var("allow.origin") else {
        return;
    };
    let headers = [
        ("Access-Control-Allow-Origin", Some(origin)),
        ("Access-Control-Allow-Credentials", var("allow.credentials")),
        ("Access-Control-Expose-Headers", var("expose.headers")),
    ];
    for (name, value) in headers {
        if let Some(value) = value {
            ctx.response.headers.set(name, &value);
        }
    }
}

impl Cors {
    fn render(&self, ctx: &mut MessageContext, template: &Template) -> Result<String, Fault> {
        let missing = |name: &&str| ctx.get(name).is_none_or(|v| v.is_null());
        let unresolved = template.required_variables().into_iter().find(missing);
        match unresolved
            .filter(|_| !self.0.ignore_unresolved)
            .map(str::to_string)
        {
            Some(variable) => {
                let args = [self.0.name.as_str(), variable.as_str()];
                Err(UNRESOLVED_VARIABLE.fail(ctx, "cors", &self.0.name, &args))
            }
            None => Ok(template.render(ctx)),
        }
    }

    fn preflight_response(&self, ctx: &MessageContext, accepted: bool) -> Message {
        let mut response = Message::response(200);
        response.reason = "OK".into();
        if accepted {
            apply_preflight_headers(ctx, &mut response);
        }
        response
    }
}

fn apply_preflight_headers(ctx: &MessageContext, response: &mut Message) {
    let headers = [
        ("Access-Control-Allow-Origin", "allow.origin"),
        ("Access-Control-Allow-Methods", "allow.methods"),
        ("Access-Control-Allow-Headers", "allow.headers"),
        ("Access-Control-Max-Age", "max.age"),
        ("Access-Control-Allow-Credentials", "allow.credentials"),
    ];
    for (header, variable) in headers {
        if let Some(value) = variable_text(ctx, &format!("{VARS}.{variable}")) {
            response.headers.set(header, &value);
        }
    }
}

impl Cors {
    fn decide(&self, ctx: &mut MessageContext, origin: String) -> Result<Decision, Fault> {
        let config = &self.0;
        let header = |ctx: &MessageContext, name: &str| {
            ctx.request
                .headers
                .get(name)
                .unwrap_or_default()
                .to_string()
        };
        let method = header(ctx, "Access-Control-Request-Method");
        let origins = self.render(ctx, &config.allow_origins)?;
        Ok(Decision {
            preflight: ctx.request.verb.eq_ignore_ascii_case("OPTIONS") && !method.is_empty(),
            origin_allowed: listed(&origins, &origin),
            headers: header(ctx, "Access-Control-Request-Headers"),
            allow_methods: self.render(ctx, &config.allow_methods)?,
            allow_headers: self.render(ctx, &config.allow_headers)?,
            expose: match &config.expose_headers {
                Some(template) => self.render(ctx, template)?,
                None => String::new(),
            },
            origin,
            method,
            origins,
        })
    }
}

#[async_trait]
impl Policy for Cors {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        if ctx.in_response {
            apply_response_headers(ctx);
            return Ok(());
        }
        let origin = ctx
            .request
            .headers
            .get("Origin")
            .unwrap_or_default()
            .to_string();
        if origin.is_empty() {
            return Ok(());
        }
        let decision = self.decide(ctx, origin)?;
        decision.record(ctx, &self.0);
        if decision.preflight && self.0.generate_preflight_response {
            ctx.response = self.preflight_response(ctx, decision.accepted());
            ctx.set(SKIP_TO_RESPONSE, true);
        }
        Ok(())
    }
}
