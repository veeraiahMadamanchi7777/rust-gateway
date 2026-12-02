//! One callout, ready to send: it owns everything it needs, so it can be
//! awaited in the flow or left to run on its own (no `<Response>`).

use super::balancer::Balancer;
use gw_core::ports::{ConnectOptions, Exchange, LocalProxy, OutboundRequest, TlsOptions};
use gw_core::{Message, Services};
use gw_domain::sigv4::Resolved;
use std::sync::Arc;
use std::time::Duration;

/// One try at an HTTP destination: the load balancer member (0 without a
/// balancer), the full URL and the TLS to use.
pub struct Attempt {
    pub member: usize,
    pub url: String,
    pub tls: Option<TlsOptions>,
}

pub enum Destination {
    Http {
        attempts: Vec<Attempt>,
        balancer: Option<Arc<Balancer>>,
    },
    Local(LocalProxy),
}

pub struct Call {
    pub destination: Destination,
    pub message: Message,
    pub timeout: Duration,
    /// `<AwsSigV4>` with its credentials: each attempt is signed as sent.
    pub signing: Option<Resolved>,
}

/// The base URL followed by the request message's path and query.
pub fn full_url(base: &str, message: &Message) -> String {
    let mut url = base.to_string();
    if !message.path.is_empty() && message.path != "/" {
        url = format!(
            "{}/{}",
            url.trim_end_matches('/'),
            message.path.trim_start_matches('/')
        );
    }
    if !message.query.is_empty() {
        let separator = if url.contains('?') { '&' } else { '?' };
        let query = gw_core::url_code::query_string(message.query.iter());
        url.push_str(&format!("{separator}{query}"));
    }
    url
}

/// A call to another proxy of the environment, without the network.
async fn local(services: &Services, proxy: &LocalProxy, call: Call) -> Result<Message, String> {
    let reply = services.flows.call_proxy(proxy, call.message);
    let reply = tokio::time::timeout(call.timeout, reply).await;
    let reply = reply.map_err(|_| format!("timed out after {:?}", call.timeout))?;
    reply.map_err(|fault| fault.message)
}

/// The request for one attempt, signed for its URL when it must be.
fn signed(
    message: &Message,
    signing: Option<&Resolved>,
    services: &Services,
    url: &str,
) -> Message {
    let mut message = message.clone();
    if let Some(signing) = signing {
        let now = services.clock.now();
        let headers = &mut message.headers;
        signing.sign(&message.verb, url, headers, &message.body, now);
    }
    message
}

impl Call {
    /// Send the request; with a load balancer, the next server is tried
    /// when one cannot be reached. The error is a reason, as text.
    pub async fn run(self, services: Arc<Services>) -> Result<Message, String> {
        let (attempts, balancer) = match self.destination {
            Destination::Http { attempts, balancer } => (attempts, balancer),
            Destination::Local(ref proxy) => {
                let proxy = proxy.clone();
                return local(&services, &proxy, self).await;
            }
        };
        let mut last = "no target server is available".to_string();
        for attempt in attempts {
            let message = signed(
                &self.message,
                self.signing.as_ref(),
                &services,
                &attempt.url,
            );
            let exchange = Exchange {
                request: OutboundRequest {
                    url: attempt.url,
                    message,
                    timeout: self.timeout,
                },
                options: ConnectOptions {
                    tls: attempt.tls,
                    ..ConnectOptions::default()
                },
                body: None,
                stream_response: false,
            };
            let balancer = balancer.as_deref();
            balancer.inspect(|b| b.started(attempt.member));
            let reply = services.http.exchange(exchange).await;
            balancer.inspect(|b| b.finished(attempt.member, reply.is_ok()));
            match reply {
                Ok(answer) => return Ok(answer.message),
                Err(error) => last = error.to_string(),
            }
        }
        Err(last)
    }
}
