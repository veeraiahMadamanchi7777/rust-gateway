use super::{port, seconds, HealthProbe};
use crate::target::server::TargetServer;
use async_trait::async_trait;
use gw_core::ports::{HttpClient, OutboundRequest};
use gw_core::{Element, Message};
use std::sync::Arc;

/// `<HTTPMonitor>`: sends `<Request>` and compares the answer with
/// `<SuccessResponse>`. Without one, any answer counts as healthy.
pub struct HttpProbe {
    http: Arc<dyn HttpClient>,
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
    pub fn parse(monitor: &Element, http: Arc<dyn HttpClient>) -> Result<HttpProbe, String> {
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
        Ok(HttpProbe {
            http,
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
        match self.http.send(request).await {
            Ok(response) => self.expected(&response),
            Err(_) => false,
        }
    }
}
