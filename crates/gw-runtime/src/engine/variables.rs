//! The flow variables the runtime sets before the first flow runs.
//! `request.*`, `response.*` and `message.*` come from the context itself.
//! The context is sealed afterwards: a bundle cannot change the read-only
//! ones (`gw_core::is_read_only`).

use super::ClientInfo;
use crate::router::Matched;
use gw_core::{FlowStage, Message, MessageContext};
use std::time::UNIX_EPOCH;

pub fn new_context(matched: &Matched, request: Message, client: &ClientInfo) -> MessageContext {
    let endpoint = &matched.proxy.proxy_endpoints[matched.endpoint];
    let url = format!("{}://{}{}", client.scheme, client.host, request.uri());
    let services = matched.env.services.clone();
    let now = services.clock.now();
    let mut ctx = MessageContext::with_services(request, services);
    ctx.set("organization.name", matched.env.organization.as_str());
    ctx.set("environment.name", matched.env.name.as_str());
    ctx.set("apiproxy.name", matched.proxy.name.as_str());
    ctx.set("apiproxy.revision", matched.proxy.revision.as_str());
    ctx.set("proxy.name", endpoint.name.as_str());
    ctx.set("proxy.basepath", endpoint.base_path.as_str());
    ctx.set("proxy.pathsuffix", matched.suffix.as_str());
    ctx.set("proxy.url", url);
    ctx.set("client.ip", client.ip.as_str());
    ctx.set("client.host", client.ip.as_str());
    ctx.set("client.port", client.port as i64);
    ctx.set("client.scheme", client.scheme.as_str());
    ctx.set("request.version", client.version.as_str());
    ctx.set("messageid", uuid::Uuid::new_v4().to_string());
    let millis = now.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis()) as i64;
    ctx.set("system.timestamp", millis);
    ctx.set("client.received.start.timestamp", millis);
    ctx.set("system.time", httpdate::fmt_http_date(now));
    ctx.enter_stage(FlowStage::ProxyRequest);
    ctx.seal();
    ctx
}
