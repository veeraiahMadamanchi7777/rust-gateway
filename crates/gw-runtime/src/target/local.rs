//! `<LocalTargetConnection>`: proxy chaining. The request goes straight to
//! another proxy of the same environment, without the network.

use super::Bodies;
use crate::deployment::Environment;
use crate::engine::{exchange, ClientInfo, Handled};

/// The client address a chained proxy sees.
const LOCAL_IP: &str = "127.0.0.1";
use crate::router::Matched;
use gw_core::ports::read_all;
use gw_core::{Element, Fault, MessageContext, Variables};
use gw_expr::Template;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

pub enum LocalTarget {
    /// `<APIProxy>` and optionally `<ProxyEndpoint>` (the first when absent).
    /// Both are message templates.
    Proxy {
        proxy: Template,
        endpoint: Option<Template>,
    },
    /// `<Path>`, a message template: routed like a request from outside.
    Path(Template),
}

fn template(text: &str) -> Result<Template, String> {
    Template::parse(text.trim()).map_err(|e| e.to_string())
}

fn not_found(what: &str) -> Fault {
    let message = format!("Unable to identify proxy for local target {what}");
    let code = "messaging.adaptors.http.flow.ApplicationNotFound";
    Fault::new("ApplicationNotFound", code, 404, &message)
}

impl LocalTarget {
    pub fn parse(element: &Element) -> Result<LocalTarget, String> {
        if let Some(proxy) = element.child_text("APIProxy") {
            let endpoint = element.child_text("ProxyEndpoint").map(template);
            return Ok(LocalTarget::Proxy {
                proxy: template(proxy)?,
                endpoint: endpoint.transpose()?,
            });
        }
        let path = element.child_text("Path");
        let path = path.ok_or("<LocalTargetConnection> needs an <APIProxy> or a <Path>")?;
        Ok(LocalTarget::Path(template(path)?))
    }

    /// The proxy endpoint this connection leads to, and the path to send.
    fn resolve(&self, env: &Arc<Environment>, ctx: &MessageContext) -> Option<(Matched, String)> {
        let suffix = ctx.get("proxy.pathsuffix").map(|v| v.to_string());
        let suffix = suffix.unwrap_or_default();
        match self {
            LocalTarget::Path(path) => {
                let full = format!("{}{suffix}", path.render(ctx));
                Some((env.route_local(&full)?, full))
            }
            LocalTarget::Proxy { proxy, endpoint } => {
                let (name, endpoint) =
                    (proxy.render(ctx), endpoint.as_ref().map(|e| e.render(ctx)));
                let proxy = env.proxies.iter().find(|p| p.name == name)?;
                let wanted = |name: &String| endpoint.as_ref().is_none_or(|e| e == name);
                let index = proxy.proxy_endpoints.iter().position(|e| wanted(&e.name))?;
                let path = format!("{}{suffix}", proxy.proxy_endpoints[index].base_path);
                let matched = Matched {
                    env: env.clone(),
                    proxy: proxy.clone(),
                    endpoint: index,
                    suffix,
                };
                Some((matched, path))
            }
        }
    }

    pub async fn send(
        &self,
        env: &Arc<Environment>,
        ctx: &mut MessageContext,
        bodies: &mut Bodies,
    ) -> Result<(), Fault> {
        let text = |name: &str| ctx.get(name).map(|v| v.to_string()).unwrap_or_default();
        let resolved = self.resolve(env, ctx);
        let (matched, path) = resolved.ok_or_else(|| not_found("proxy"))?;
        let mut request = ctx.request.clone();
        request.path = path;
        if let Some(body) = bodies.request.take() {
            let read = read_all(body, usize::MAX).await;
            request.body = read.map_err(super::faults::of_io)?;
        }
        // Apigee: a chained call comes from a local address.
        let client = ClientInfo {
            ip: LOCAL_IP.to_string(),
            port: 0,
            host: text("request.header.host"),
            scheme: text("client.scheme"),
            version: text("request.version"),
        };
        let handled = chained(matched, request, client).await;
        ctx.set_response(handled.response);
        bodies.response = handled.body;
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
        let mut ctx = MessageContext::new(gw_core::Message::default());
        ctx.set("proxy.pathsuffix", std::mem::take(&mut request.path));
        let resolved = self.resolve(env, &ctx);
        let (matched, path) = resolved.ok_or_else(|| not_found("proxy"))?;
        request.path = path;
        let client = ClientInfo {
            ip: LOCAL_IP.to_string(),
            scheme: "http".to_string(),
            ..ClientInfo::default()
        };
        let mut handled = chained(matched, request, client).await;
        if let Some(body) = handled.body.take() {
            let read = read_all(body, usize::MAX).await;
            handled.response.body = read.map_err(super::faults::of_io)?;
        }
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
    Box::pin(async move { exchange::run(matched, request, None, &client).await })
}
