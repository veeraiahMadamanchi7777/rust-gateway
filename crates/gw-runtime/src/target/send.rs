//! The backend call: one attempt for a URL, or attempts across the load
//! balancer's servers with retry and failure counting.

use super::config::{HttpTarget, Upstream};
use super::faults::{error_response, of_io, unavailable};
use super::pool::Pool;
use super::server::TargetServer;
use super::url::{join, keep_only, outbound, tail};
use super::Bodies;
use crate::deployment::Environment;
use gw_core::ports::{
    read_all, Answer, ConnectOptions, Exchange, HttpError, OutboundRequest, TlsOptions,
};
use gw_core::{Fault, MessageContext, Variables};
use gw_domain::SslInfo;
use gw_expr::Template;

type Outcome = Result<Answer, HttpError>;

/// One request on its way to the backend.
pub struct Call<'a> {
    pub env: &'a Environment,
    pub ctx: &'a mut MessageContext,
    pub bodies: &'a mut Bodies,
}

impl HttpTarget {
    pub async fn send(&self, mut call: Call<'_>) -> Result<(), Fault> {
        // A policy that set `target.url` decides the whole URL.
        let fixed = call.ctx.get("target.url").map(|v| v.to_string());
        let ssl = self.ssl.as_deref();
        let outcome = match (&self.upstream, fixed) {
            (Upstream::Pool { pool, path }, None) => self.balanced(&mut call, pool, path).await?,
            (Upstream::Url(url), None) => {
                let tail = tail(call.ctx, &self.properties);
                let url = join(&url.render(call.ctx), &tail);
                self.attempt(&mut call, url, ssl).await
            }
            (_, Some(url)) => self.attempt(&mut call, url, ssl).await,
        };
        self.accept(call, outcome.map_err(of_io)?).await
    }

    /// The TLS options for `url`: none for plain HTTP, and none when the
    /// block's `Enabled` is false (the URL's scheme still decides TLS).
    fn tls(
        &self,
        call: &Call<'_>,
        url: &str,
        ssl: Option<&SslInfo>,
    ) -> Result<Option<TlsOptions>, HttpError> {
        let ssl = ssl.filter(|ssl| url.starts_with("https://") && ssl.enabled(call.ctx, true));
        let resolved = ssl.map(|ssl| ssl.resolve(call.ctx, &call.env.tls));
        let mut tls = resolved.transpose().map_err(|e| HttpError::tls(&e))?;
        if !self.properties.tls_resumption {
            tls.get_or_insert_with(TlsOptions::default)
                .no_session_resumption = true;
        }
        if let (Some(tls), Some(enforce)) = (tls.as_mut(), call.env.ssl_enforce) {
            tls.enforce = enforce;
            tls.ignore_validation_errors &= !enforce;
        }
        Ok(tls)
    }

    async fn attempt(&self, call: &mut Call<'_>, url: String, ssl: Option<&SslInfo>) -> Outcome {
        call.ctx.set("target.url", url.as_str());
        let properties = &self.properties;
        let options = ConnectOptions {
            connect_timeout: Some(properties.connect_timeout),
            keepalive_timeout: Some(properties.keepalive_timeout),
            tls: self.tls(call, &url, ssl)?,
            max_response_bytes: Some(properties.response_limit),
            http10: !properties.http11 || client_sent_http10(call.ctx),
        };
        let body = call.bodies.request.take();
        let mut message = outbound(&call.ctx.request, properties, body.is_some());
        if let (Some(compression), None) = (properties.compression, &body) {
            compression.apply(&mut message);
        }
        let request = OutboundRequest {
            url,
            message,
            timeout: properties.io_timeout,
        };
        let exchange = Exchange {
            request,
            options,
            body,
            stream_response: properties.response_streaming,
        };
        call.env.services.http.exchange(exchange).await
    }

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
    async fn balanced(
        &self,
        call: &mut Call<'_>,
        pool: &Pool,
        path: &Template,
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
                self.attempt(call, url, ssl).await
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

    /// Store the response; a status outside `success.codes` is a fault
    /// that carries the backend's response as its own, read in full.
    async fn accept(&self, call: Call<'_>, answer: Answer) -> Result<(), Fault> {
        crate::engine::request_limits::check_response(&answer.message)?;
        let (ctx, mut response) = (call.ctx, answer.message);
        if let Some(peer) = answer.peer {
            ctx.set("target.ip", peer.ip().to_string());
        }
        keep_only(&mut response, |name| {
            self.properties.response_headers.keeps(name)
        });
        ctx.set_response(response);
        ctx.in_response = true;
        call.bodies.response = answer.body;
        let status = ctx.response().status;
        if self.properties.success.contains(status) {
            return Ok(());
        }
        if status == 405 && !self.properties.pass_405 {
            ctx.response_mut().status = 502;
        }
        if let Some(body) = call.bodies.response.take() {
            let read = read_all(body, self.properties.response_limit).await;
            ctx.response_mut().body = read.map_err(of_io)?;
        }
        let mut fault = error_response(ctx.response().status);
        fault.response = Some(Box::new(ctx.response().clone()));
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

/// Whether the client's request was HTTP/1.0 (`request.version`).
fn client_sent_http10(ctx: &gw_core::MessageContext) -> bool {
    use gw_core::Variables;
    ctx.get("request.version")
        .is_some_and(|v| v.to_string() == "1.0")
}
