use crate::context::MessageContext;
use crate::fault::Fault;

/// Receives events from the flow engine. Trace, metrics and the access log
/// are observers, so the engine itself contains no logging code. Every
/// method has an empty default; an observer implements only what it needs.
/// Where a request is in the flow order is `ctx.info().stage`.
pub trait FlowObserver: Send + Sync {
    /// A request matched a proxy; its context is set up and no flow has
    /// run yet.
    fn request_started(&self, _ctx: &MessageContext) {}
    fn flow_entered(&self, _ctx: &MessageContext, _flow: &str) {}
    fn step_skipped(&self, _ctx: &MessageContext, _policy: &str) {}
    fn step_finished(&self, _ctx: &MessageContext, _policy: &str, _result: Result<(), &Fault>) {}
    /// The request is about to be sent to the backend of target endpoint
    /// `target`.
    fn target_started(&self, _ctx: &MessageContext, _target: &str) {}
    /// The backend of `target` answered; `ctx.response` holds its answer.
    fn target_responded(&self, _ctx: &MessageContext, _target: &str) {}
    fn request_finished(&self, _ctx: &MessageContext) {}
}
