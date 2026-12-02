use crate::fault::Fault;
use crate::message::Message;
use crate::services::Services;
use crate::value::{Value, Variables};
use crate::variables::message_variable;
use std::collections::HashMap;
use std::sync::Arc;

/// Everything known about one request while it is processed: the request,
/// the response, the flow variables and the current fault.
#[derive(Clone)]
pub struct MessageContext {
    pub request: Message,
    pub response: Message,
    /// Messages created by policies, by variable name (ServiceCallout, AssignMessage).
    pub messages: HashMap<String, Message>,
    /// The fault being handled, when the request is in the error flow.
    pub fault: Option<Fault>,
    /// True once the response flow has started; `message.*` then means the response.
    pub in_response: bool,
    variables: HashMap<String, Value>,
    services: Option<Arc<Services>>,
    id: u64,
}

/// Hands every context a different id.
static NEXT_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

impl MessageContext {
    /// A context with no services wired in; enough for policies that only
    /// read and change the message and variables.
    pub fn new(request: Message) -> Self {
        MessageContext {
            request,
            response: Message::default(),
            messages: HashMap::new(),
            fault: None,
            in_response: false,
            variables: HashMap::new(),
            services: None,
            id: NEXT_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
        }
    }

    pub fn with_services(request: Message, services: Arc<Services>) -> Self {
        MessageContext {
            services: Some(services),
            ..MessageContext::new(request)
        }
    }

    /// This context's id, unique in the process. Unlike `messageid`, no
    /// policy can change it, so observers key their state on it.
    pub fn id(&self) -> u64 {
        self.id
    }

    /// The stores, clock and HTTP client. A policy that needs them fails
    /// with a fault when the context was built without them.
    pub fn services(&self) -> Result<Arc<Services>, Fault> {
        self.services.clone().ok_or_else(|| {
            Fault::new(
                "ServicesUnavailable",
                "internal.ServicesUnavailable",
                500,
                "services are not configured",
            )
        })
    }

    pub fn set(&mut self, name: &str, value: impl Into<Value>) {
        self.variables.insert(name.to_string(), value.into());
    }

    pub fn remove(&mut self, name: &str) {
        self.variables.remove(name);
    }

    /// The message `message.*` variables refer to at this point in the flow.
    pub fn current_message(&self) -> &Message {
        if self.in_response {
            &self.response
        } else {
            &self.request
        }
    }

    fn built_in(&self, name: &str) -> Option<Value> {
        let (prefix, rest) = name.split_once('.')?;
        let message = match prefix {
            "request" => &self.request,
            "response" => &self.response,
            "message" => self.current_message(),
            _ => self.messages.get(prefix)?,
        };
        message_variable(message, rest)
    }
}

/// A variable set explicitly wins over a built-in one of the same name.
impl Variables for MessageContext {
    fn get(&self, name: &str) -> Option<Value> {
        self.variables
            .get(name)
            .cloned()
            .or_else(|| self.built_in(name))
    }
}
