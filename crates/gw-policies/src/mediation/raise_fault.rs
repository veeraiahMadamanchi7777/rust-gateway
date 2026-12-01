//! RaiseFault: stop the flow with a custom fault response.

use async_trait::async_trait;
use gw_core::{ConfigError, Fault, Message, MessageContext, Policy, PolicyDef};
use gw_kit::{ElementReader, FaultSpec, MessageMutator, MessageRef};
use std::sync::Arc;

const RAISE_FAULT: FaultSpec = FaultSpec::from_code("steps.raisefault.RaiseFault", 500, "{0}");

/// The name the fault response is built under before it joins the fault.
const SCRATCH: &str = "raisefault.response";

pub struct RaiseFault {
    name: String,
    response: Option<MessageMutator>,
    ignore_unresolved: bool,
    short_reason: bool,
}

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    let response = match reader.child("FaultResponse") {
        Some(element) => Some(MessageMutator::from_element(
            &def.name,
            element.element(),
            &def.resources,
        )?),
        None => None,
    };
    Ok(Arc::new(RaiseFault {
        name: def.name.clone(),
        response,
        ignore_unresolved: reader.bool("IgnoreUnresolvedVariables", true)?,
        short_reason: reader.bool("ShortFaultReason", false)?,
    }))
}

impl RaiseFault {
    fn reason(&self) -> String {
        if self.short_reason {
            self.name.clone()
        } else {
            format!("Raising fault. Fault name : {}", self.name)
        }
    }

    /// Build the fault response with the same actions AssignMessage has.
    fn build_response(&self, ctx: &mut MessageContext) -> Result<Option<Message>, String> {
        let Some(mutator) = &self.response else {
            return Ok(None);
        };
        let scratch = MessageRef::Named(SCRATCH.to_string());
        scratch.put(ctx, Message::response(RAISE_FAULT.status));
        let applied = mutator.apply(ctx, &scratch, self.ignore_unresolved);
        let built = ctx.messages.remove(SCRATCH);
        applied
            .map(|()| built)
            .map_err(|error| format!("{}: {error:?}", self.reason()))
    }
}

#[async_trait]
impl Policy for RaiseFault {
    /// Always fails: raising the fault is the point of the policy.
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let (response, reason) = match self.build_response(ctx) {
            Ok(response) => (response, self.reason()),
            Err(reason) => (None, reason),
        };
        // The page documents both as an empty string when not available.
        ctx.set("fault.type", "");
        ctx.set("fault.category", "");
        let mut fault = RAISE_FAULT.raise(ctx, &self.name, &[&reason]);
        if let Some(response) = response {
            fault.status = response.status;
            fault.response = Some(Box::new(response));
        }
        Err(fault)
    }
}
