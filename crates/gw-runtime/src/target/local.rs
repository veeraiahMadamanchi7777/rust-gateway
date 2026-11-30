//! `<LocalTargetConnection>`: proxy chaining. The request goes straight to
//! another proxy of the same environment, without the network.

use crate::deployment::Environment;
use crate::engine::{exchange, ClientInfo, Handled};
use crate::router::Matched;
use gw_core::{Element, Fault, MessageContext, Variables};
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

pub enum LocalTarget {
    /// `<APIProxy>` and optionally `<ProxyEndpoint>` (the first when absent).
    Proxy {
        proxy: String,
        endpoint: Option<String>,
    },
    /// `<Path>`: routed like a request from outside.
    Path(String),
}

fn not_found(what: &str) -> Fault {
    let message = format!("Unable to identify proxy for local target {what}");
    let code = "messaging.adaptors.http.flow.ApplicationNotFound";
    Fault::new("ApplicationNotFound", code, 404, &message)
}

impl LocalTarget {
    pub fn parse(element: &Element) -> Result<LocalTarget, String> {
        if let Some(proxy) = element.child_text("APIProxy") {
            let endpoint = element.child_text("ProxyEndpoint").map(str::to_string);
            return Ok(LocalTarget::Proxy {
                proxy: proxy.to_string(),
                endpoint,
            });
        }
        let path = element.child_text("Path");
        let path = path.ok_or("<LocalTargetConnection> needs an <APIProxy> or a <Path>")?;
        Ok(LocalTarget::Path(path.to_string()))
    }

    /// The proxy endpoint this connection leads to, and the path to send.
    fn resolve(&self, env: &Arc<Environment>, suffix: &str) -> Option<(Matched, String)> {
        match self {
            LocalTarget::Path(path) => {
                let full = format!("{path}{suffix}");
                Some((env.route_local(&full)?, full))
            }
            LocalTarget::Proxy { proxy, endpoint } => {
                let proxy = env.proxies.iter().find(|p| &p.name == proxy)?;
                let wanted = |name: &String| endpoint.as_ref().is_none_or(|e| e == name);
                let index = proxy.proxy_endpoints.iter().position(|e| wanted(&e.name))?;
                let path = format!("{}{suffix}", proxy.proxy_endpoints[index].base_path);
                let matched = Matched {
                    env: env.clone(),
                    proxy: proxy.clone(),
                    endpoint: index,
                    suffix: suffix.to_string(),
                };
                Some((matched, path))
            }
        }
    }

    pub async fn send(
        &self,
        env: &Arc<Environment>,
        ctx: &mut MessageContext,
    ) -> Result<(), Fault> {
        let text = |name: &str| ctx.get(name).map(|v| v.to_string()).unwrap_or_default();
        let resolved = self.resolve(env, &text("proxy.pathsuffix"));
        let (matched, path) = resolved.ok_or_else(|| not_found("proxy"))?;
        let mut request = ctx.request.clone();
        request.path = path;
        let client = ClientInfo {
            ip: text("client.ip"),
            port: 0,
            host: text("request.header.host"),
            scheme: text("client.scheme"),
        };
        let handled = chained(matched, request, client).await;
        ctx.response = handled.response;
        ctx.in_response = true;
        if let Some(after) = handled.after {
            after.run().await;
        }
        Ok(())
    }
}

impl LocalTarget {
    /// A policy's call to another proxy (ServiceCallout): `request.path`
    /// is what follows the proxy's base path or the `<Path>`.
    pub(crate) async fn call(
        &self,
        env: &Arc<Environment>,
        mut request: gw_core::Message,
    ) -> Result<gw_core::Message, Fault> {
        let suffix = std::mem::take(&mut request.path);
        let resolved = self.resolve(env, &suffix);
        let (matched, path) = resolved.ok_or_else(|| not_found("proxy"))?;
        request.path = path;
        let client = ClientInfo {
            ip: "127.0.0.1".to_string(),
            scheme: "http".to_string(),
            ..ClientInfo::default()
        };
        let handled = chained(matched, request, client).await;
        if let Some(after) = handled.after {
            after.run().await;
        }
        Ok(handled.response)
    }
}

/// Boxed because a chained proxy may itself chain to another.
fn chained(
    matched: Matched,
    request: gw_core::Message,
    client: ClientInfo,
) -> Pin<Box<dyn Future<Output = Handled> + Send>> {
    Box::pin(async move { exchange::run(matched, request, &client).await })
}
