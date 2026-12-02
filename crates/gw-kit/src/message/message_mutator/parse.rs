use super::assign_variable::AssignVariable;
use super::copy::CopySpec;
use super::fields::Fields;
use super::remove::RemoveSpec;
use super::set::SetSpec;
use super::{Action, Resources};
use crate::ElementReader;
use gw_core::{ConfigError, Element};
use std::sync::Arc;

/// Elements Apigee documents that this gateway cannot honour, refused by
/// name so a bundle using them is not deployed to behave differently:
/// `(parent, child)`.
const NOT_SUPPORTED: [(&str, &str); 2] = [
    ("AssignVariable", "PropertySetRef"),
    ("Set", "Authentication"),
];

/// The action an element describes, or `None` when it is not an action.
pub fn action(
    policy: &str,
    element: &Element,
    resources: &Arc<Resources>,
) -> Result<Option<Action>, ConfigError> {
    let reader = ElementReader::new(policy, element);
    refuse_unsupported(reader)?;
    Ok(Some(match element.name.as_str() {
        "Add" => Action::Add(Fields::parse(reader)?),
        "Set" => Action::Set(Box::new(SetSpec::parse(reader)?)),
        "Copy" => Action::Copy(CopySpec::parse(reader)?),
        "Remove" => Action::Remove(RemoveSpec::parse(reader)?),
        "AssignVariable" => Action::Assign(AssignVariable::parse(reader, resources)?),
        _ => return Ok(None),
    }))
}

fn refuse_unsupported(reader: ElementReader<'_>) -> Result<(), ConfigError> {
    let name = reader.element().name.as_str();
    for (parent, child) in NOT_SUPPORTED {
        if name == parent && reader.child(child).is_some() {
            return Err(reader.error(child, "is not supported by this gateway"));
        }
    }
    Ok(())
}
