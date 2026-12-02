//! Flow variables of a `MessageContext`: plain ones in a map; the
//! built-in ones read from the request, the response, the named messages
//! and `RequestInfo`.

use crate::context::MessageContext;
use crate::flow_signals::SKIP_TO_RESPONSE;
use crate::read_only::is_read_only;
use crate::value::{Value, Variables};
use crate::variables::message_variable;

/// The stage as a variable, for conditions and the trace; read only.
const FLOW_STAGE: &str = "gateway.flow.stage";

impl MessageContext {
    /// Set a flow variable. A read-only variable of a sealed context is
    /// left as it is; policies that set a variable a bundle names use
    /// `gw_kit::set_variable`, which reports that as an error.
    /// `SKIP_TO_RESPONSE` set to true by a policy's own code is
    /// `respond_now`.
    pub fn set(&mut self, name: &str, value: impl Into<Value>) {
        if name == SKIP_TO_RESPONSE || !(self.sealed && is_read_only(name)) {
            self.set_built_in(name, value);
        }
    }

    /// Set a variable whose name the bundle chose (a KVM `assignTo`, an
    /// HMAC `<Output>`, a FlowCallout parameter): in a sealed context a
    /// read-only variable, the gateway's own signals included, is left
    /// as it is. True when the variable was set.
    pub fn set_named(&mut self, name: &str, value: impl Into<Value>) -> bool {
        if self.sealed && is_read_only(name) {
            return false;
        }
        self.set_built_in(name, value);
        true
    }

    /// Set a variable whether or not it is read only: for the runtime.
    pub fn set_built_in(&mut self, name: &str, value: impl Into<Value>) {
        if name == SKIP_TO_RESPONSE {
            self.responding = value.into().to_string().eq_ignore_ascii_case("true");
            return;
        }
        match self.info.field_mut(name) {
            Some(field) => *field = value.into().to_string(),
            None => {
                self.variables.insert(name.to_string(), value.into());
            }
        }
    }

    pub fn remove(&mut self, name: &str) {
        if name == SKIP_TO_RESPONSE {
            self.responding = false;
            return;
        }
        if self.sealed && is_read_only(name) {
            return;
        }
        match self.info.field_mut(name) {
            Some(field) => field.clear(),
            None => {
                self.variables.remove(name);
            }
        }
    }

    fn built_in(&self, name: &str) -> Option<Value> {
        if let Some(field) = self.info.field(name) {
            return (!field.is_empty()).then(|| Value::from(field.as_str()));
        }
        if name == SKIP_TO_RESPONSE {
            return self.responding.then_some(Value::Bool(true));
        }
        if name == FLOW_STAGE {
            return self.info.stage.map(|stage| Value::from(stage.name()));
        }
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
