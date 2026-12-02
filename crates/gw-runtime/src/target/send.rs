//! The backend call: one attempt for a URL (across the load balancer's
//! servers in `balanced.rs`). With `<AwsSigV4>`, the credentials are read
//! before any attempt and each attempt is signed last, as it is sent.

use super::config::{HttpTarget, Upstream};
use super::faults::{credentials_missing, error_response, of_io};
use super::url::{join, keep_only, outbound, tail};
use super::Bodies;
use crate::deployment::Environment;
use gw_core::ports::{
    read_all, Answer, ConnectOptions, Exchange, HttpError, OutboundRequest, TlsOptions,
};
use gw_core::{Fault, Message, MessageContext, Variables};
use gw_domain::sigv4::{process_environment, Resolved};
use gw_domain::SslInfo;

pub(super) type Outcome = Result<Answer, HttpError>;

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
        let signing = self.signing(call.ctx)?;
        let signing = signing.as_ref();
        let ssl = self.ssl.as_deref();
        let outcome = match (&self.upstream, fixed) {
            (Upstream::Pool { pool, path }, None) => {
                self.balanced(&mut call, (pool, path), signing).await?
            }
            (Upstream::Url(url), None) => {
                let tail = tail(call.ctx, &self.properties);
                let url = join(&url.render(call.ctx), &tail);
                self.attempt(&mut call, url, (ssl, signing)).await
            }
            (_, Some(url)) => self.attempt(&mut call, url, (ssl, signing)).await,
        };
        self.accept(call, outcome.map_err(of_io)?).await
    }

    /// The `<AwsSigV4>` credentials, read now: a fault before any call
    /// when one is missing.
    fn signing(&self, ctx: &MessageContext) -> Result<Option<Resolved>, Fault> {
        let Some(sigv4) = &self.sigv4 else {
            return Ok(None);
        };
        let resolved = sigv4.resolve(ctx, &process_environment);
        resolved
            .map(Some)
            .map_err(|reason| credentials_missing(&reason))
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

    pub(super) async fn attempt(
        &self,
        call: &mut Call<'_>,
        url: String,
        (ssl, signing): (Option<&SslInfo>, Option<&Resolved>),
    ) -> Outcome {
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
        if let Some(signing) = signing {
            sign(call, signing, &url, &mut message);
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

/// Sign the message as it will be sent. The body is buffered: a target
/// with `<AwsSigV4>` cannot stream its request.
fn sign(call: &Call<'_>, signing: &Resolved, url: &str, message: &mut Message) {
    let now = call.env.services.clock.now();
    let (verb, body) = (message.verb.clone(), std::mem::take(&mut message.body));
    signing.sign(&verb, url, &mut message.headers, &body, now);
    message.body = body;
}

/// Whether the client's request was HTTP/1.0 (`request.version`).
fn client_sent_http10(ctx: &gw_core::MessageContext) -> bool {
    use gw_core::Variables;
    ctx.get("request.version")
        .is_some_and(|v| v.to_string() == "1.0")
}
