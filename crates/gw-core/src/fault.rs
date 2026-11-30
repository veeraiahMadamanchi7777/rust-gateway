use crate::message::Message;

/// An error raised while processing a request. It stops the current flow
/// and sends processing to the fault rules.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fault {
    /// Short name matched by `fault.name` in conditions, such as `InvalidApiKey`.
    pub name: String,
    /// Full error code, such as `oauth.v2.InvalidApiKey`.
    pub code: String,
    /// HTTP status sent to the client unless a fault rule changes it.
    pub status: u16,
    pub message: String,
    /// The policy that raised the fault, when one did.
    pub policy: Option<String>,
    /// A complete response supplied by the raiser (RaiseFault), which then
    /// replaces the default body.
    pub response: Option<Box<Message>>,
}

impl Fault {
    pub fn new(name: &str, code: &str, status: u16, message: &str) -> Self {
        Fault {
            name: name.to_string(),
            code: code.to_string(),
            status,
            message: message.to_string(),
            policy: None,
            response: None,
        }
    }

    pub fn from_policy(mut self, policy: &str) -> Self {
        self.policy = Some(policy.to_string());
        self
    }

    /// The error body Apigee sends when no fault rule shapes the response.
    pub fn default_body(&self) -> String {
        serde_json::json!({
            "fault": { "faultstring": self.message, "detail": { "errorcode": self.code } }
        })
        .to_string()
    }
}
