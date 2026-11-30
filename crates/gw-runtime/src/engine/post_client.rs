use super::step_runner::StepRunner;
use crate::router::Matched;
use gw_core::MessageContext;

/// What remains once the response has gone to the client: PostClientFlow
/// and the end-of-request notification to the observers.
pub struct AfterSend {
    matched: Matched,
    ctx: MessageContext,
}

impl AfterSend {
    pub(crate) fn new(matched: Matched, ctx: MessageContext) -> Self {
        AfterSend { matched, ctx }
    }

    pub async fn run(mut self) {
        let env = &self.matched.env;
        let endpoint = &self.matched.proxy.proxy_endpoints[self.matched.endpoint];
        let runner = StepRunner::new(env.observer.as_ref());
        if !endpoint.post_client.is_empty() {
            runner.enter(&mut self.ctx, "PostClientFlow");
            // The response is gone; a fault here has nowhere to go.
            let _ = runner.run(&endpoint.post_client, &mut self.ctx).await;
        }
        env.observer.request_finished(&self.ctx);
    }
}
