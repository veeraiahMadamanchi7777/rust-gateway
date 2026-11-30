//! Changes to a message as Apigee policies configure them: `<Add>`,
//! `<Set>`, `<Copy>`, `<Remove>` and `<AssignVariable>`, run in document
//! order. AssignMessage, RaiseFault's `<FaultResponse>` and
//! ServiceCallout's `<Request>` are all built on this.

mod assign_variable;
mod copy;
mod fields;
mod parse;
mod payload;
mod remove;
mod selection;
mod set;

use crate::MessageRef;
use gw_core::{ConfigError, Element, Message, MessageContext};
use std::collections::BTreeMap;

/// Why a mutation could not be applied. Each policy maps these to its own
/// fault catalog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MutateError {
    /// A referenced variable, or the target message, does not exist.
    UnresolvedVariable(String),
    /// The `<Copy>` source is a variable that is not a message.
    NotAMessage(String),
}

enum Action {
    Add(fields::Fields),
    Set(Box<set::SetSpec>),
    Copy(copy::CopySpec),
    Remove(remove::RemoveSpec),
    Assign(assign_variable::AssignVariable),
}

/// The bundle's resource files, by path.
pub type Resources = BTreeMap<String, Vec<u8>>;

pub struct MessageMutator {
    actions: Vec<Action>,
}

impl MessageMutator {
    /// Read every action element directly under `element`, in order.
    /// Other children are ignored, so a whole policy element can be passed.
    pub fn from_element(
        policy: &str,
        element: &Element,
        resources: &Resources,
    ) -> Result<Self, ConfigError> {
        let mut actions = Vec::new();
        for child in &element.children {
            if let Some(action) = parse::action(policy, child, resources)? {
                actions.push(action);
            }
        }
        Ok(MessageMutator { actions })
    }

    pub fn is_empty(&self) -> bool {
        self.actions.is_empty()
    }

    /// Apply every action to the target message. With `ignore_unresolved`
    /// an unresolved variable renders as an empty string instead of failing.
    pub fn apply(
        &self,
        ctx: &mut MessageContext,
        target: &MessageRef,
        ignore_unresolved: bool,
    ) -> Result<(), MutateError> {
        for action in &self.actions {
            match action {
                Action::Add(fields) => fields
                    .render(ctx, ignore_unresolved)?
                    .add_to(message(ctx, target)?),
                Action::Set(spec) => spec
                    .render(ctx, ignore_unresolved)?
                    .set_on(message(ctx, target)?),
                Action::Copy(spec) => spec.apply(ctx, target)?,
                Action::Remove(spec) => spec.apply(message(ctx, target)?),
                Action::Assign(assign) => assign.apply(ctx, ignore_unresolved)?,
            }
        }
        Ok(())
    }
}

fn message<'a>(
    ctx: &'a mut MessageContext,
    target: &MessageRef,
) -> Result<&'a mut Message, MutateError> {
    target
        .get_mut(ctx)
        .ok_or_else(|| MutateError::UnresolvedVariable(target.name().to_string()))
}
