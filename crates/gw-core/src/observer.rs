use crate::context::MessageContext;
use crate::fault::Fault;

/// Receives events from the flow engine. Trace, metrics and the access log
/// are observers, so the engine itself contains no logging code. Every
/// method has an empty default; an observer implements only what it needs.
pub trait FlowObserver: Send + Sync {
    fn flow_entered(&self, _ctx: &MessageContext, _flow: &str) {}
    fn step_skipped(&self, _ctx: &MessageContext, _policy: &str) {}
    fn step_finished(&self, _ctx: &MessageContext, _policy: &str, _result: Result<(), &Fault>) {}
    fn request_finished(&self, _ctx: &MessageContext) {}
}
