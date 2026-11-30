//! ServiceCallout: call another service from the flow and keep its
//! response in a variable.

mod config;
mod faults;

use async_trait::async_trait;
use config::Connection;
use faults::*;
use gw_core::ports::OutboundRequest;
use gw_core::{ConfigError, Fault, Message, MessageContext, Policy, PolicyDef, Variables};
use gw_kit::{render_checked, ElementReader, FaultDef, MessageMutator, MessageRef};
use std::sync::Arc;

const DEFAULT_REQUEST_VARIABLE: &str = "servicecallout.request";

pub struct ServiceCallout {
    name: String,
    request: MessageRef,
    clear_payload: bool,
    mutator: MessageMutator,
    ignore_unresolved: bool,
    response: Option<MessageRef>,
    connection: Connection,
}

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    let request = reader.child("Request");
    let variable = request.and_then(|r| r.attr("variable"));
    let empty = gw_core::Element::default();
    let actions = request.map_or(&empty, |r| r.element());
    Ok(Arc::new(ServiceCallout {
        name: def.name.clone(),
        request: MessageRef::Named(variable.unwrap_or(DEFAULT_REQUEST_VARIABLE).to_string()),
        clear_payload: request.is_none_or(|r| r.element().bool_attr("clearPayload", true)),
        mutator: MessageMutator::from_element(&def.name, actions, &def.resources)?,
        ignore_unresolved: match request {
            Some(request) => request.bool("IgnoreUnresolvedVariables", false)?,
            None => false,
        },
        response: reader.text("Response").map(MessageRef::parse),
        connection: Connection::parse(reader)?,
    }))
}

/// A fault definition with its message argument.
type Failure = (FaultDef, String);

impl ServiceCallout {
    /// Find or create the request message and apply the `<Request>` actions.
    fn build_request(&self, ctx: &mut MessageContext) -> Result<(String, Message), Failure> {
        let name = self.request.name().to_string();
        match self.request.get(ctx) {
            Some(message) if message.verb.is_empty() && message.status != 0 => {
                return Err((REQUEST_VARIABLE_NOT_REQUEST_MESSAGE_TYPE, name))
            }
            Some(_) => {}
            None if ctx.get(&name).is_some() => {
                return Err((REQUEST_VARIABLE_NOT_MESSAGE_TYPE, name))
            }
            None => self.request.put(ctx, Message::request("GET", "")),
        }
        let failed = |reason: String| (EXECUTION_FAILED, reason);
        self.mutator
            .apply(ctx, &self.request, self.ignore_unresolved)
            .map_err(|e| failed(format!("{e:?}")))?;
        let base = render_checked(&self.connection.url, ctx, self.ignore_unresolved)
            .map_err(|name| failed(format!("unresolved variable {name}")))?;
        let message = self.request.get(ctx).cloned().unwrap_or_default();
        Ok((full_url(&base, &message), message))
    }

    async fn call(&self, ctx: &mut MessageContext) -> Result<(), Failure> {
        let (url, message) = self.build_request(ctx)?;
        ctx.set(
            &format!("servicecallout.{}.target.url", self.name),
            url.as_str(),
        );
        ctx.set("servicecallout.requesturi", message.uri());
        if self.clear_payload {
            ctx.messages.remove(self.request.name());
        }
        let http = ctx
            .services()
            .map_err(|f| (EXECUTION_FAILED, f.message))?
            .http
            .clone();
        let request = OutboundRequest {
            url,
            message,
            timeout: self.connection.timeout,
        };
        let response = http
            .send(request)
            .await
            .map_err(|e| (EXECUTION_FAILED, e.to_string()))?;
        let status = response.status;
        if let Some(variable) = &self.response {
            variable.put(ctx, response);
        }
        if self.connection.is_success(status) {
            Ok(())
        } else {
            Err((
                EXECUTION_FAILED,
                format!("ResponseCode {status} is treated as error"),
            ))
        }
    }
}

/// The connection URL followed by the request message's path and query.
fn full_url(base: &str, message: &Message) -> String {
    let mut url = base.to_string();
    if !message.path.is_empty() && message.path != "/" {
        url = format!(
            "{}/{}",
            url.trim_end_matches('/'),
            message.path.trim_start_matches('/')
        );
    }
    for (name, value) in &message.query {
        let separator = if url.contains('?') { '&' } else { '?' };
        url.push_str(&format!("{separator}{name}={value}"));
    }
    url
}

#[async_trait]
impl Policy for ServiceCallout {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let result = self.call(ctx).await;
        result.map_err(|(fault, reason)| fault.raise(ctx, &self.name, &[&reason]))
    }
}
