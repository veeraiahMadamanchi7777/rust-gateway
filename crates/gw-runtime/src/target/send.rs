//! The backend call: one attempt for a URL, or attempts across the load
//! balancer's servers with retry and failure counting.

use super::config::{HttpTarget, Upstream};
use super::pool::Pool;
use super::url::{join, outbound, tail};
use gw_core::ports::{HttpClient, HttpError, OutboundRequest};
use gw_core::{Fault, Message, MessageContext, Variables};
use gw_expr::Template;

type Outcome = Result<Message, HttpError>;

const PREFIX: &str = "messaging.adaptors.http.flow";

fn unavailable(name: &str) -> Fault {
    let message = "The Service is temporarily unavailable";
    Fault::new(name, &format!("{PREFIX}.{name}"), 503, message)
}

fn io_fault(error: HttpError) -> Fault {
    match error {
        HttpError::Timeout(_) => {
            let code = format!("{PREFIX}.GatewayTimeout");
            Fault::new("GatewayTimeout", &code, 504, "Gateway Timeout")
        }
        HttpError::Connect(_) | HttpError::Io(_) => unavailable("ServiceUnavailable"),
    }
}

impl HttpTarget {
    pub async fn send(&self, http: &dyn HttpClient, ctx: &mut MessageContext) -> Result<(), Fault> {
        // A policy that set `target.url` decides the whole URL.
        let fixed = ctx.get("target.url").map(|v| v.to_string());
        let outcome = match (&self.upstream, fixed) {
            (Upstream::Pool { pool, path }, None) => self.balanced(http, ctx, pool, path).await?,
            (Upstream::Url(url), None) => {
                let url = join(&url.render(ctx), &tail(ctx));
                self.attempt(http, ctx, url).await
            }
            (_, Some(url)) => self.attempt(http, ctx, url).await,
        };
        self.accept(ctx, outcome.map_err(io_fault)?)
    }

    async fn attempt(
        &self,
        http: &dyn HttpClient,
        ctx: &mut MessageContext,
        url: String,
    ) -> Outcome {
        ctx.set("target.url", url.as_str());
        let request = OutboundRequest {
            url,
            message: outbound(&ctx.request),
            timeout: self.io_timeout,
        };
        http.send(request).await
    }

    /// Try servers until one answers healthily, each at most once.
    async fn balanced(
        &self,
        http: &dyn HttpClient,
        ctx: &mut MessageContext,
        pool: &Pool,
        path: &Template,
    ) -> Result<Outcome, Fault> {
        let mut tried = Vec::new();
        let mut last = None;
        while let Some(index) = pool.pick(&tried) {
            let server = &pool.members[index].server;
            ctx.set("loadbalancing.targetserver", server.name.as_str());
            let base = join(&server.base_url(), &path.render(ctx));
            let outcome = {
                let _in_flight = pool.lease(index);
                self.attempt(http, ctx, join(&base, &tail(ctx))).await
            };
            if matches!(&outcome, Ok(response) if !pool.unhealthy.contains(response.status)) {
                pool.succeeded(index);
                return Ok(outcome);
            }
            pool.failed(index);
            tried.push(index);
            note_failed(ctx, pool, &tried);
            last = Some(outcome);
            if !pool.retry {
                break;
            }
        }
        last.ok_or_else(|| unavailable("NoActiveTargets"))
    }

    /// Store the response; a status outside `success.codes` is a fault
    /// that carries the backend's response as its own.
    fn accept(&self, ctx: &mut MessageContext, response: Message) -> Result<(), Fault> {
        ctx.response = response;
        ctx.in_response = true;
        let status = ctx.response.status;
        if self.success.contains(status) {
            return Ok(());
        }
        let message = format!("The backend answered with status {status}");
        let code = format!("{PREFIX}.ErrorResponseCode");
        let mut fault = Fault::new("ErrorResponseCode", &code, status, &message);
        fault.response = Some(Box::new(ctx.response.clone()));
        Err(fault)
    }
}

fn note_failed(ctx: &mut MessageContext, pool: &Pool, tried: &[usize]) {
    let names: Vec<&str> = tried
        .iter()
        .map(|i| pool.members[*i].server.name.as_str())
        .collect();
    ctx.set("loadbalancing.failedservers", names.join(","));
}
