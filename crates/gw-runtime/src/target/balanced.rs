//! A call across the load balancer's servers, with retry and failure
//! counting. Each attempt is built (and signed) for its own server.

use super::config::HttpTarget;
use super::faults::unavailable;
use super::pool::Pool;
use super::send::{Call, Outcome};
use super::server::TargetServer;
use super::url::{join, tail};
use gw_core::{Fault, MessageContext};
use gw_domain::sigv4::Resolved;
use gw_expr::Template;

impl HttpTarget {
    /// Apigee retries a load-balanced request up to three times.
    const RETRIES: usize = 3;

    /// `scheme://host:port` of a server: TLS when its own `sSLInfo` says
    /// so, or else when the endpoint's `<SSLInfo>` is enabled.
    fn base(&self, call: &Call<'_>, server: &TargetServer) -> String {
        let endpoint = self.ssl.as_ref().filter(|_| server.ssl.is_none());
        let tls = server.tls || endpoint.is_some_and(|ssl| ssl.enabled(call.ctx, false));
        let scheme = if tls { "https" } else { "http" };
        format!("{scheme}://{}:{}", server.host, server.port)
    }

    /// Try servers until one answers healthily, each at most once and at
    /// most `RETRIES` times after the first. A streamed request body can
    /// be sent only once, so it is not retried.
    pub(super) async fn balanced(
        &self,
        call: &mut Call<'_>,
        (pool, path): (&Pool, &Template),
        signing: Option<&Resolved>,
    ) -> Result<Outcome, Fault> {
        let once = call.bodies.request.is_some() || !pool.retry;
        let mut tried = Vec::new();
        let mut last = None;
        while let Some(index) = pool.pick(&tried) {
            let server = &pool.members[index].server;
            call.ctx
                .set("loadbalancing.targetserver", server.name.as_str());
            let base = join(&self.base(call, server), &path.render(call.ctx));
            let url = join(&base, &tail(call.ctx, &self.properties));
            let ssl = server.ssl.as_deref().or(self.ssl.as_deref());
            let outcome = {
                let _in_flight = pool.lease(index);
                self.attempt(call, url, (ssl, signing)).await
            };
            if matches!(&outcome, Ok(answer) if !pool.unhealthy.contains(answer.message.status)) {
                pool.succeeded(index);
                return Ok(outcome);
            }
            pool.failed(index);
            tried.push(index);
            note_failed(call.ctx, pool, &tried);
            last = Some(outcome);
            if once || tried.len() > Self::RETRIES {
                break;
            }
        }
        last.ok_or_else(|| unavailable("NoActiveTargets"))
    }
}

fn note_failed(ctx: &mut MessageContext, pool: &Pool, tried: &[usize]) {
    let names: Vec<&str> = tried
        .iter()
        .map(|i| pool.members[*i].server.name.as_str())
        .collect();
    ctx.set("loadbalancing.failedservers", names.join(","));
}
