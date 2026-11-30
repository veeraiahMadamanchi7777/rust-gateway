//! The typed shape of a bundle. The loaders fill it; the runtime reads it.

mod endpoint;
mod flow;
mod proxy;

pub use endpoint::{ProxyEndpoint, RouteRule, RouteTarget, TargetConnection, TargetEndpoint};
pub use flow::{DefaultFaultRule, FaultRule, Flow, Step};
pub use proxy::{ApiProxy, Resources, SharedFlow, SharedFlowBundle};
