//! AssignMessage: create or change a request or response message and
//! assign flow variables.

mod faults;
mod target;

use async_trait::async_trait;
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef};
use gw_kit::{ElementReader, MessageMutator};
use std::sync::Arc;
use target::Target;

pub struct AssignMessage {
    name: String,
    target: Target,
    mutator: MessageMutator,
    ignore_unresolved: bool,
}

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    Ok(Arc::new(AssignMessage {
        name: def.name.clone(),
        target: Target::parse(reader),
        mutator: MessageMutator::from_element(&def.name, &def.config, &def.resources)?,
        ignore_unresolved: reader.bool("IgnoreUnresolvedVariables", false)?,
    }))
}

#[async_trait]
impl Policy for AssignMessage {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let result = match self.target.resolve(ctx) {
            Ok(target) => self.mutator.apply(ctx, &target, self.ignore_unresolved),
            Err(error) => Err(error),
        };
        result.map_err(|error| faults::raise(ctx, &self.name, error))
    }
}
