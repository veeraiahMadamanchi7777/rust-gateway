use crate::TestServices;
use gw_core::{Message, MessageContext, Services, Value};
use std::sync::Arc;

/// Starts a `MessageContext` for a policy test:
///
/// ```
/// use gw_testkit::{request, TestServices};
/// let kit = TestServices::new();
/// let ctx = request("GET", "/weather")
///     .header("x-api-key", "abc")
///     .var("proxy.basepath", "/weather")
///     .services(&kit)
///     .build();
/// assert_eq!(ctx.request.headers.get("X-Api-Key"), Some("abc"));
/// ```
pub fn request(verb: &str, path: &str) -> ContextBuilder {
    ContextBuilder {
        request: Message::request(verb, path),
        response: None,
        variables: Vec::new(),
        services: None,
    }
}

pub struct ContextBuilder {
    request: Message,
    response: Option<Message>,
    variables: Vec<(String, Value)>,
    services: Option<Arc<Services>>,
}

impl ContextBuilder {
    /// Adds a request header (keeps earlier values of the same name).
    pub fn header(mut self, name: &str, value: &str) -> Self {
        self.request.headers.add(name, value);
        self
    }

    pub fn query(mut self, name: &str, value: &str) -> Self {
        self.request
            .query
            .push((name.to_string(), value.to_string()));
        self
    }

    pub fn body(mut self, body: impl AsRef<[u8]>) -> Self {
        self.request.body = body.as_ref().to_vec();
        self
    }

    /// Sets a flow variable.
    pub fn var(mut self, name: &str, value: impl Into<Value>) -> Self {
        self.variables.push((name.to_string(), value.into()));
        self
    }

    /// Puts the context in the response flow with this response.
    pub fn response(mut self, response: Message) -> Self {
        self.response = Some(response);
        self
    }

    /// Gives the context the stores, clock and fakes of `kit`.
    pub fn services(mut self, kit: &TestServices) -> Self {
        self.services = Some(kit.services.clone());
        self
    }

    pub fn build(self) -> MessageContext {
        let mut ctx = match self.services {
            Some(services) => MessageContext::with_services(self.request, services),
            None => MessageContext::new(self.request),
        };
        if let Some(response) = self.response {
            ctx.set_response(response);
            ctx.in_response = true;
        }
        for (name, value) in self.variables {
            ctx.set(&name, value);
        }
        ctx
    }
}
