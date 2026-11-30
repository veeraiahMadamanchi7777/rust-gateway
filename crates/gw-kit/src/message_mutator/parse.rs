use super::assign_variable::AssignVariable;
use super::copy::CopySpec;
use super::fields::Fields;
use super::remove::RemoveSpec;
use super::set::SetSpec;
use super::{Action, Resources};
use crate::ElementReader;
use gw_core::{ConfigError, Element};

/// The action an element describes, or `None` when it is not an action.
pub fn action(
    policy: &str,
    element: &Element,
    resources: &Resources,
) -> Result<Option<Action>, ConfigError> {
    let reader = ElementReader::new(policy, element);
    Ok(Some(match element.name.as_str() {
        "Add" => Action::Add(Fields::parse(reader)?),
        "Set" => Action::Set(Box::new(SetSpec::parse(reader)?)),
        "Copy" => Action::Copy(CopySpec::parse(reader)),
        "Remove" => Action::Remove(RemoveSpec::parse(reader)),
        "AssignVariable" => Action::Assign(AssignVariable::parse(reader, resources)?),
        _ => return Ok(None),
    }))
}
