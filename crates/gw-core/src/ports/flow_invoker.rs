use crate::context::MessageContext;
use crate::fault::Fault;
use crate::message::Message;
use async_trait::async_trait;

/// A proxy of the same environment, as `<LocalTargetConnection>` names it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LocalProxy {
    /// `<APIProxy>` and optionally `<ProxyEndpoint>` (the first when absent).
    Named {
        proxy: String,
        endpoint: Option<String>,
    },
    /// `<Path>`: routed like a request from outside.
    Path(String),
}

/// Runs a shared flow by name. The runtime implements it; the FlowCallout
/// policy calls it, which keeps policies independent of the runtime.
#[async_trait]
pub trait FlowInvoker: Send + Sync {
    async fn invoke(&self, shared_flow: &str, ctx: &mut MessageContext) -> Result<(), Fault>;

    /// Send `request` to another proxy of the same environment without the
    /// network and return its response (ServiceCallout's
    /// `<LocalTargetConnection>`). `request.path` is what follows the
    /// proxy's base path, or the `<Path>`. The default refuses, for
    /// invokers that know no proxies.
    async fn call_proxy(&self, target: &LocalProxy, request: Message) -> Result<Message, Fault> {
        let _ = request;
        let message = format!("local calls are not available here ({target:?})");
        let code = "messaging.adaptors.http.flow.ApplicationNotFound";
        Err(Fault::new("ApplicationNotFound", code, 404, &message))
    }
}
