//! FlowCallout: run a shared flow from inside a proxy or another shared
//! flow.

use async_trait::async_trait;
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef, Value, Variables};
use gw_expr::Template;
use gw_kit::{ElementReader, RefOrValue};
use std::sync::Arc;

/// Set to the shared flow's name while it runs.
const SHARED_FLOW_NAME: &str = "apigee.edge.sharedflow.name";

// The policy has no faults of its own. `flow.SharedFlowNotFound` (500) is
// raised by the `FlowInvoker` when the shared flow is not deployed, and
// faults raised inside the shared flow pass through unchanged.

/// A `<Parameter>`: a variable that exists while the shared flow runs.
struct Parameter {
    name: String,
    source: RefOrValue,
    /// The literal form may be a message template.
    template: Option<Template>,
}

pub struct FlowCallout {
    shared_flow: String,
    parameters: Vec<Parameter>,
}

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    let mut parameters = Vec::new();
    let list = reader.child("Parameters");
    for parameter in list.iter().flat_map(|p| p.children("Parameter")) {
        let name = parameter
            .attr("name")
            .ok_or_else(|| reader.error("Parameter", "needs a `name` attribute"))?;
        let source = RefOrValue::parse(parameter.element());
        let template = source
            .literal_value()
            .map(|text| Template::parse(text))
            .transpose()
            .map_err(|e| reader.error("Parameter", &e.message))?;
        parameters.push(Parameter {
            name: name.to_string(),
            source,
            template,
        });
    }
    Ok(Arc::new(FlowCallout {
        shared_flow: reader.required("SharedFlowBundle")?.to_string(),
        parameters,
    }))
}

impl Parameter {
    fn value(&self, ctx: &MessageContext) -> Option<Value> {
        let rendered = || self.template.as_ref().map(|t| Value::Str(t.render(ctx)));
        match self.source.has_reference() {
            true => self.source.resolve(ctx).map(Value::Str),
            false => rendered(),
        }
    }
}

#[async_trait]
impl Policy for FlowCallout {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let flows = ctx.services()?.flows.clone();
        let mut before = vec![(SHARED_FLOW_NAME, ctx.get(SHARED_FLOW_NAME))];
        ctx.set(SHARED_FLOW_NAME, self.shared_flow.as_str());
        for parameter in &self.parameters {
            before.push((parameter.name.as_str(), ctx.get(&parameter.name)));
            match parameter.value(ctx) {
                Some(value) => {
                    ctx.set_named(&parameter.name, value);
                }
                None => ctx.remove(&parameter.name),
            }
        }
        let result = flows.invoke(&self.shared_flow, ctx).await;
        // Parameters are visible only during the shared flow's execution.
        for (name, value) in before {
            match value {
                Some(value) => ctx.set(name, value),
                None => ctx.remove(name),
            }
        }
        result
    }
}
