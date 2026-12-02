//! ServiceCallout: call another service from the flow and keep its
//! response in a variable. Without `<Response>` the call is sent and the
//! flow goes on without waiting for it.

mod balancer;
mod call;
mod config;
mod faults;
mod route;
mod tls;

use async_trait::async_trait;
use call::Call;
use config::Connection;
use faults::*;
use gw_core::{ConfigError, Fault, Message, MessageContext, Policy, PolicyDef, Variables};
use gw_domain::sigv4::{process_environment, Resolved};
use gw_kit::{ElementReader, MessageMutator, MessageRef, Refusal};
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
type Failure = Refusal;

fn failed(reason: String) -> Failure {
    EXECUTION_FAILED.with(&[&reason])
}

impl ServiceCallout {
    /// Find or create the request message and apply the `<Request>` actions.
    fn build_request(&self, ctx: &mut MessageContext) -> Result<Message, Failure> {
        let name = self.request.name().to_string();
        match self.request.get(ctx) {
            Some(message) if message.verb.is_empty() && message.status != 0 => {
                return Err(REQUEST_VARIABLE_NOT_REQUEST_MESSAGE_TYPE.with(&[&name]))
            }
            Some(_) => {}
            None if ctx.get(&name).is_some() => {
                return Err(REQUEST_VARIABLE_NOT_MESSAGE_TYPE.with(&[&name]))
            }
            None => self.request.put(ctx, Message::request("GET", "")),
        }
        self.mutator
            .apply(ctx, &self.request, self.ignore_unresolved)
            .map_err(|e| failed(format!("{e:?}")))?;
        Ok(self.request.get(ctx).cloned().unwrap_or_default())
    }

    /// The `<AwsSigV4>` credentials, read before the call is made.
    fn signing(&self, ctx: &MessageContext) -> Result<Option<Resolved>, Failure> {
        let Some(sigv4) = &self.connection.sigv4 else {
            return Ok(None);
        };
        let resolved = sigv4.resolve(ctx, &process_environment);
        let missing = |reason: String| AWS_SIGV4_CREDENTIALS_MISSING.with(&[&reason]);
        resolved.map(Some).map_err(missing)
    }

    async fn call(&self, ctx: &mut MessageContext) -> Result<(), Failure> {
        let message = self.build_request(ctx)?;
        let signing = self.signing(ctx)?;
        let request = (&message, self.ignore_unresolved);
        let destination = route::destination(&self.connection, &self.name, ctx, request).await;
        let destination = destination.map_err(failed)?;
        if self.clear_payload {
            ctx.messages.remove(self.request.name());
        }
        let services = ctx.services().map_err(|f| failed(f.message))?;
        let call = Call {
            destination,
            message,
            timeout: self.connection.timeout,
            signing,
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
        result.map_err(|refusal| refusal.raise(ctx, &self.name))
    }
}
