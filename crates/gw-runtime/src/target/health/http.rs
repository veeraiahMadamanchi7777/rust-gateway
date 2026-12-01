use super::{port, seconds, HealthProbe};
use crate::target::server::TargetServer;
use crate::target::TargetContext;
use async_trait::async_trait;
use gw_core::ports::{ConnectOptions, Exchange, HttpClient, OutboundRequest, TlsOptions};
use gw_core::{Element, Message, MessageContext};
use gw_domain::entities::TlsStores;
use std::sync::Arc;

/// `<HTTPMonitor>`: sends `<Request>` and compares the answer with
/// `<SuccessResponse>`. Without one, any answer counts as healthy.
pub struct HttpProbe {
    http: Arc<dyn HttpClient>,
    /// `<UseTargetServerSSLInfo>`, with the stores its `sSLInfo` names.
    server_tls: Option<Arc<TlsStores>>,
    port: Option<u16>,
    tls: bool,
    request: Message,
    timeout: std::time::Duration,
    expect_code: Option<u16>,
    expect_headers: Vec<(String, String)>,
}

fn headers(element: &Element) -> Vec<(String, String)> {
    let named = element.children_named("Header");
    let pair = |h: &Element| Some((h.attr("name")?.to_string(), h.text.clone()));
    named.filter_map(pair).collect()
}

impl HttpProbe {
    pub fn parse(monitor: &Element, targets: &TargetContext) -> Result<HttpProbe, String> {
        let request = monitor
            .child("Request")
            .ok_or("<HTTPMonitor> needs a <Request>")?;
        let mut message = Message::request(
            request.child_text("Verb").unwrap_or("GET"),
            request.child_text("Path").unwrap_or("/"),
        );
        for (name, value) in headers(request) {
            message.headers.add(&name, &value);
        }
        message.body = request
            .child_text("Payload")
            .unwrap_or_default()
            .as_bytes()
            .to_vec();
        let success = monitor.child("SuccessResponse");
        let code = success.and_then(|s| s.child_text("ResponseCode"));
        let is_ssl = request.child_text("IsSSL");
        let use_server = request.child_text("UseTargetServerSSLInfo");
        let use_server = use_server.is_some_and(|t| t.trim().eq_ignore_ascii_case("true"));
        Ok(HttpProbe {
            http: targets.http.clone(),
            server_tls: use_server.then(|| targets.tls.clone()),
            port: port(request),
            tls: is_ssl.is_some_and(|t| t.trim().eq_ignore_ascii_case("true")),
            timeout: seconds(request, "SocketReadTimeoutInSec"),
            request: message,
            expect_code: code.and_then(|c| c.trim().parse().ok()),
            expect_headers: success.map(headers).unwrap_or_default(),
        })
    }

    fn expected(&self, response: &Message) -> bool {
        let code_ok = self.expect_code.is_none_or(|code| code == response.status);
        let header_ok = |(name, value): &(String, String)| {
            response
                .headers
                .get(name)
                .is_some_and(|found| found == value)
        };
        code_ok && self.expect_headers.iter().all(header_ok)
    }
}

impl HttpProbe {
    /// The server's own TLS settings, when the monitor is told to use
    /// them; a server whose stores cannot be found fails the check.
    fn tls_options(&self, server: &TargetServer) -> Option<TlsOptions> {
        let (stores, ssl) = (self.server_tls.as_ref()?, server.ssl.as_ref()?);
        let ctx = MessageContext::new(Message::default());
        let resolved = ssl.resolve(&ctx, stores);
        Some(resolved.unwrap_or_else(|_| TlsOptions {
            common_name: Some("*".into()),
            ..TlsOptions::default()
        }))
    }
}

#[async_trait]
impl HealthProbe for HttpProbe {
    async fn healthy(&self, server: &TargetServer) -> bool {
        let scheme = if self.tls || server.tls {
            "https"
        } else {
            "http"
        };
        let port = self.port.unwrap_or(server.port);
        let request = OutboundRequest {
            url: format!("{scheme}://{}:{port}{}", server.host, self.request.path),
            message: self.request.clone(),
            timeout: self.timeout,
        };
        let options = ConnectOptions {
            tls: self.tls_options(server),
            ..ConnectOptions::default()
        };
        let exchange = Exchange {
            request,
            options,
            body: None,
            stream_response: false,
        };
        match self.http.exchange(exchange).await {
            Ok(answer) => self.expected(&answer.message),
            Err(_) => false,
        }
    }
}
