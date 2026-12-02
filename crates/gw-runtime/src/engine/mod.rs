//! The request path: one request through flows, routing, the target and
//! fault handling, against the deployment snapshot it started with.

mod buffering;
pub(crate) mod exchange;
mod fault;
mod flows;
mod forward;
pub(crate) mod invoker;
mod post_client;
pub(crate) mod request_limits;
mod route;
mod skip;
pub mod step_runner;
mod variables;

pub use post_client::AfterSend;
pub use step_runner::StepRunner;

use crate::deployment::{Deployment, DeploymentHandle};
use gw_core::ports::BodyStream;
use gw_core::{Fault, Message};
use std::sync::Arc;

/// What the listener knows about the caller.
#[derive(Debug, Clone, Default)]
pub struct ClientInfo {
    pub ip: String,
    pub port: u16,
    /// The Host header (or HTTP/2 authority), port included.
    pub host: String,
    /// `http` or `https`.
    pub scheme: String,
    /// The HTTP version the client used, such as `1.1` (`request.version`).
    pub version: String,
}

/// The response for the client, and the work left for after it is sent.
pub struct Handled {
    pub response: Message,
    /// The response body when it is streamed; `response.body` is then empty.
    pub body: Option<BodyStream>,
    pub after: Option<AfterSend>,
}

/// Serves requests from whatever deployment is current when each arrives.
pub struct Gateway {
    handle: Arc<DeploymentHandle>,
}

impl Gateway {
    pub fn new(handle: Arc<DeploymentHandle>) -> Self {
        Gateway { handle }
    }

    /// The deployment in service now.
    pub fn deployment(&self) -> Arc<Deployment> {
        self.handle.load()
    }

    pub async fn handle(&self, request: Message, client: ClientInfo) -> Handled {
        self.handle_stream(request, None, client).await
    }

    /// As [`handle`](Self::handle), with the request body still unread:
    /// the proxy endpoint that takes the request decides whether it is
    /// buffered (up to its limit) or streamed.
    pub async fn handle_stream(
        &self,
        request: Message,
        body: Option<BodyStream>,
        client: ClientInfo,
    ) -> Handled {
        if let Err(fault) = request_limits::check_request(&request) {
            let response = fault::response_for(&fault);
            return Handled {
                response,
                body: None,
                after: None,
            };
        }
        let deployment = self.handle.load();
        match deployment.route(&client.host, &request.path) {
            Some(matched) => exchange::run(matched, request, body, &client).await,
            None => Handled {
                response: fault::response_for(&not_found(&client.host, &request.path)),
                body: None,
                after: None,
            },
        }
    }
}

fn not_found(host: &str, path: &str) -> Fault {
    let message = format!("Unable to identify proxy for host: {host} and url: {path}");
    let code = "messaging.adaptors.http.flow.ApplicationNotFound";
    Fault::new("ApplicationNotFound", code, 404, &message)
}
