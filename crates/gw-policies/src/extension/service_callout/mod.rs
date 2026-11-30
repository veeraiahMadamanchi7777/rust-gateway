//! ServiceCallout: call another service from the flow and keep its
//! response in a variable. Without `<Response>` the call is sent and the
//! flow goes on without waiting for it.

mod balancer;
mod call;
mod config;
mod faults;

use async_trait::async_trait;
use call::{full_url, Call, Destination};
use config::{Connection, Route};
use faults::*;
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

fn failed(reason: String) -> Failure {
    (EXECUTION_FAILED, reason)
}

/// A URL without its scheme and authority.
fn request_uri(url: &str) -> &str {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    rest.find(['/', '?']).map_or("/", |start| &rest[start..])
}

impl ServiceCallout {
    /// Find or create the request message and apply the `<Request>` actions.
    fn build_request(&self, ctx: &mut MessageContext) -> Result<Message, Failure> {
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
        self.mutator
            .apply(ctx, &self.request, self.ignore_unresolved)
            .map_err(|e| failed(format!("{e:?}")))?;
        Ok(self.request.get(ctx).cloned().unwrap_or_default())
    }

    /// Where this call goes, with the variables the policy documents.
    async fn destination(
        &self,
        ctx: &mut MessageContext,
        message: &Message,
    ) -> Result<Destination, Failure> {
        let unresolved = |name: String| failed(format!("unresolved variable {name}"));
        let render = |template, ctx: &MessageContext| {
            render_checked(template, ctx, self.ignore_unresolved).map_err(unresolved)
        };
        let (bases, balancer) = match &self.connection.route {
            Route::Local(proxy) => {
                ctx.set("servicecallout.requesturi", message.uri());
                return Ok(Destination::Local(proxy.clone()));
            }
            Route::Url(url) => (vec![(0, render(url, ctx)?)], None),
            Route::Pool { balancer, path } => {
                let path = render(path, ctx)?;
                let services = ctx.services().map_err(|f| failed(f.message))?;
                let attempts = balancer.attempts(&services).await.map_err(failed)?;
                let with_path = |(member, base): (usize, String)| (member, base + &path);
                let bases = attempts.into_iter().map(with_path).collect();
                (bases, Some(balancer.clone()))
            }
        };
        let full = |(member, base): (usize, String)| (member, full_url(&base, message));
        let attempts: Vec<(usize, String)> = bases.into_iter().map(full).collect();
        let url = attempts[0].1.as_str();
        ctx.set(&format!("servicecallout.{}.target.url", self.name), url);
        ctx.set("servicecallout.requesturi", request_uri(url));
        Ok(Destination::Http { attempts, balancer })
    }

    async fn call(&self, ctx: &mut MessageContext) -> Result<(), Failure> {
        let message = self.build_request(ctx)?;
        let destination = self.destination(ctx, &message).await?;
        if self.clear_payload {
            ctx.messages.remove(self.request.name());
        }
        let services = ctx.services().map_err(|f| failed(f.message))?;
        let call = Call {
            destination,
            message,
            timeout: self.connection.timeout,
        };
        let Some(variable) = &self.response else {
            // No <Response>: the flow does not wait and never learns how
            // the call ended.
            tokio::spawn(call.run(services));
            return Ok(());
        };
        let response = call.run(services).await.map_err(failed)?;
        let status = response.status;
        variable.put(ctx, response);
        match self.connection.is_success(status) {
            true => Ok(()),
            false => Err(failed(format!("ResponseCode {status} is treated as error"))),
        }
    }
}

#[async_trait]
impl Policy for ServiceCallout {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let result = self.call(ctx).await;
        result.map_err(|(fault, reason)| fault.raise(ctx, &self.name, &[&reason]))
    }
}
