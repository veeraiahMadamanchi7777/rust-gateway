//! Changes to a message as Apigee policies configure them: `<Add>`,
//! `<Set>`, `<Copy>`, `<Remove>` and `<AssignVariable>`, run in document
//! order. AssignMessage, RaiseFault's `<FaultResponse>` and
//! ServiceCallout's `<Request>` are all built on this.

mod assign_variable;
mod copy;
mod fields;
mod parse;
mod payload;
mod picks;
mod property_set;
mod remove;
mod selection;
mod set;
mod version;

use crate::MessageRef;
use gw_core::{ConfigError, Element, Message, MessageContext};
use std::collections::BTreeMap;
use std::sync::Arc;

/// Why a mutation could not be applied. Each policy maps these to its own
/// fault catalog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MutateError {
    /// A referenced variable, or the target message, does not exist.
    UnresolvedVariable(String),
    /// The `<Copy>` source is a variable that is not a message.
    NotAMessage(String),
    /// An `<AssignVariable>` could not get the value to assign: its
    /// `<Ref>`, `<Template>` or `<ResourceURL>` did not resolve.
    SetVariableFailed(String),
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
        resources: &Arc<Resources>,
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
            let response = is_response(ctx, target);
            match action {
                Action::Add(fields) => fields
                    .render(ctx, ignore_unresolved)?
                    .add_to(message(ctx, target)?, response),
                Action::Set(spec) => {
                    let mut rendered = spec.render(ctx, ignore_unresolved)?;
                    if let Some(version) = rendered.version.take().filter(|_| !response) {
                        version::write_version(ctx, target, &version);
                    }
                    rendered.set_on(message(ctx, target)?, response)
                }
                Action::Copy(spec) => spec.apply(ctx, target, response)?,
                Action::Remove(spec) => spec.apply(message(ctx, target)?),
                Action::Assign(assign) => assign.apply(ctx, ignore_unresolved)?,
            }
        }
        Ok(())
    }
}

/// Whether the target is a response: `response`, `message` in the
/// response flow, or a custom message created as one (it has a status and
/// no verb).
fn is_response(ctx: &MessageContext, target: &MessageRef) -> bool {
    match target {
        MessageRef::Named(name) => ctx
            .messages
            .get(name)
            .is_some_and(|m| m.verb.is_empty() && m.status != 0),
        other => other.is_response(ctx),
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
