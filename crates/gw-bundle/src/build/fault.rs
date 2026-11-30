use super::steps::{condition, steps};
use super::Res;
use crate::model::{DefaultFaultRule, FaultRule};
use gw_core::Element;

/// The fault rules of an endpoint: inside `<FaultRules>`, in document order.
pub fn fault_rules(endpoint: &Element) -> Res<Vec<FaultRule>> {
    endpoint
        .children_named("FaultRules")
        .flat_map(|wrapper| wrapper.children_named("FaultRule"))
        .chain(endpoint.children_named("FaultRule"))
        .map(fault_rule)
        .collect()
}

fn fault_rule(el: &Element) -> Res<FaultRule> {
    Ok(FaultRule {
        name: el.attr("name").unwrap_or_default().to_string(),
        condition: condition(el)?,
        steps: steps(el)?,
    })
}

pub fn default_fault_rule(endpoint: &Element) -> Res<Option<DefaultFaultRule>> {
    let Some(el) = endpoint.child("DefaultFaultRule") else {
        return Ok(None);
    };
    let always = el.child_text("AlwaysEnforce").unwrap_or("false");
    Ok(Some(DefaultFaultRule {
        name: el.attr("name").unwrap_or_default().to_string(),
        steps: steps(el)?,
        always_enforce: always.eq_ignore_ascii_case("true"),
    }))
}
