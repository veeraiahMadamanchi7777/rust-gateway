//! One callout, ready to send: it owns everything it needs, so it can be
//! awaited in the flow or left to run on its own (no `<Response>`).

use super::balancer::Balancer;
use gw_core::ports::{LocalProxy, OutboundRequest};
use gw_core::{Message, Services};
use std::sync::Arc;
use std::time::Duration;

pub enum Destination {
    /// One URL, or one per load balancer attempt with its member.
    Http {
        attempts: Vec<(usize, String)>,
        balancer: Option<Arc<Balancer>>,
    },
    Local(LocalProxy),
}

pub struct Call {
    pub destination: Destination,
    pub message: Message,
    pub timeout: Duration,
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
    for (name, value) in &message.query {
        let separator = if url.contains('?') { '&' } else { '?' };
        url.push_str(&format!("{separator}{name}={value}"));
    }
    url
}

impl Call {
    /// Send the request; with a load balancer, the next server is tried
    /// when one cannot be reached. The error is a reason, as text.
    pub async fn run(self, services: Arc<Services>) -> Result<Message, String> {
        let (attempts, balancer) = match self.destination {
            Destination::Http { attempts, balancer } => (attempts, balancer),
            Destination::Local(proxy) => {
                let call = services.flows.call_proxy(&proxy, self.message);
                let reply = tokio::time::timeout(self.timeout, call).await;
                let reply = reply.map_err(|_| format!("timed out after {:?}", self.timeout))?;
                return reply.map_err(|fault| fault.message);
            }
        };
        let mut last = "no target server is available".to_string();
        for (member, url) in attempts {
            let request = OutboundRequest {
                url,
                message: self.message.clone(),
                timeout: self.timeout,
            };
            let balancer = balancer.as_deref();
            balancer.inspect(|b| b.started(member));
            let reply = services.http.send(request).await;
            balancer.inspect(|b| b.finished(member, reply.is_ok()));
            match reply {
                Ok(response) => return Ok(response),
                Err(error) => last = error.to_string(),
            }
        }
        Err(last)
    }
}
