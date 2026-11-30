use super::{ModelError, Res};
use crate::describe::describe;
use crate::model::Step;
use gw_core::Element;
use gw_expr::Condition;

/// The `<Condition>` child of an element, parsed; absent or empty is none.
pub fn condition(owner: &Element) -> Res<Option<Condition>> {
    match owner.child_text("Condition") {
        None => Ok(None),
        Some(source) => Condition::parse(source)
            .map(Some)
            .map_err(|e| ModelError::new(format!("{}/Condition", describe(owner)), e.to_string())),
    }
}

/// The `<Step>` children of a flow direction, fault rule or shared flow.
pub fn steps(parent: &Element) -> Res<Vec<Step>> {
    parent
        .children_named("Step")
        .map(|step| scoped(parent, one(step)))
        .collect()
}

fn one(step: &Element) -> Res<Step> {
    let name = step
        .child_text("Name")
        .ok_or_else(|| ModelError::new("Step", "<Name> is required"))?;
    Ok(Step {
        name: name.to_string(),
        condition: condition(step)?,
    })
}

/// Prefix an error's element with the element it was found in.
pub fn scoped<T>(parent: &Element, result: Res<T>) -> Res<T> {
    result.map_err(|e| ModelError::new(format!("{}/{}", describe(parent), e.element), e.message))
}
