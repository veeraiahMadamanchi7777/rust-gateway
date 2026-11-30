use crate::context::MessageContext;
use crate::fault::Fault;
use async_trait::async_trait;

/// Runs a shared flow by name. The runtime implements it; the FlowCallout
/// policy calls it, which keeps policies independent of the runtime.
#[async_trait]
pub trait FlowInvoker: Send + Sync {
    async fn invoke(&self, shared_flow: &str, ctx: &mut MessageContext) -> Result<(), Fault>;
}
