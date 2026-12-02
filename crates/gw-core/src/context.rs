use crate::fault::Fault;
use crate::message::Message;
use crate::request_info::{FlowStage, RequestInfo};
use crate::services::Services;
use crate::value::Value;
use std::collections::HashMap;
use std::sync::Arc;

/// Everything known about one request while it is processed: the request,
/// the response, the flow variables and the current fault.
#[derive(Clone)]
pub struct MessageContext {
    pub request: Message,
    /// `None` until the target answers or a policy writes a response.
    response: Option<Message>,
    /// Messages created by policies, by variable name (ServiceCallout, AssignMessage).
    pub messages: HashMap<String, Message>,
    /// The fault being handled, when the request is in the error flow.
    pub fault: Option<Fault>,
    /// True once the response flow has started; `message.*` then means the response.
    pub in_response: bool,
    pub(crate) variables: HashMap<String, Value>,
    services: Option<Arc<Services>>,
    id: u64,
    pub(crate) info: RequestInfo,
    /// Once sealed, `set` and `remove` leave read-only variables alone.
    pub(crate) sealed: bool,
    /// A policy has put a complete response in place.
    pub(crate) responding: bool,
}

/// Hands every context a different id.
static NEXT_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);

impl MessageContext {
    /// A context with no services wired in; enough for policies that only
    /// read and change the message and variables.
    pub fn new(request: Message) -> Self {
        MessageContext {
            request,
            response: None,
            messages: HashMap::new(),
            fault: None,
            in_response: false,
            variables: HashMap::new(),
            services: None,
            info: RequestInfo::default(),
            sealed: false,
            responding: false,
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

    /// What the runtime knows about this request.
    pub fn info(&self) -> &RequestInfo {
        &self.info
    }

    /// Set by the runtime as the request moves through the flow order.
    pub fn enter_stage(&mut self, stage: FlowStage) {
        self.info.stage = Some(stage);
    }

    /// A policy has put a complete response in `response` (a
    /// ResponseCache hit, a CORS preflight answer): the runtime skips the
    /// rest of the request flow and the target and goes on with the
    /// response flows.
    pub fn respond_now(&mut self) {
        self.responding = true;
    }

    /// True once a policy has called `respond_now`.
    pub fn responding_now(&self) -> bool {
        self.responding
    }

    /// From now on the read-only variables (`gw_core::is_read_only`) keep
    /// their values: `set` and `remove` ignore them, and only
    /// `set_built_in` changes them. The runtime seals a context once it
    /// has set them up, before the first policy runs.
    pub fn seal(&mut self) {
        self.sealed = true;
    }

    /// The message `message.*` variables refer to at this point in the flow.
    pub fn current_message(&self) -> &Message {
        if self.in_response {
            self.response()
        } else {
            &self.request
        }
    }

    /// The response; an empty message while there is none yet.
    pub fn response(&self) -> &Message {
        static EMPTY: std::sync::OnceLock<Message> = std::sync::OnceLock::new();
        self.response
            .as_ref()
            .unwrap_or_else(|| EMPTY.get_or_init(Message::default))
    }

    /// The response for changing; creates an empty one when there is none.
    pub fn response_mut(&mut self) -> &mut Message {
        self.response.get_or_insert_with(Message::default)
    }

    /// True once the target answered or a policy wrote a response.
    pub fn has_response(&self) -> bool {
        self.response.is_some()
    }

    /// Put a complete response in place.
    pub fn set_response(&mut self, response: Message) {
        self.response = Some(response);
    }

    /// Take the response out, leaving none.
    pub fn take_response(&mut self) -> Option<Message> {
        self.response.take()
    }
}
