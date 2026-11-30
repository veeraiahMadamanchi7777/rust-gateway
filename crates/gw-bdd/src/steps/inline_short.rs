//! A policy written on one line, for scenario outlines: the gherkin
//! parser reads every `<name>` of an outline as a placeholder, so an
//! outline cannot hold an XML docstring. Here the root element is built
//! from the step text and only the children come from the examples.

use crate::GatewayWorld;
use cucumber::given;

/// `Given an OAuthV2 policy "OA-Token" holding "<Operation>X</Operation>"`
/// files `<OAuthV2 name="OA-Token"><Operation>X</Operation></OAuthV2>`.
#[given(regex = r#"^an? (\w+) policy "([^"]+)" holding "(.*)"$"#)]
fn policy_holding(world: &mut GatewayWorld, kind: String, name: String, children: String) {
    let children = world.expand(&children);
    let xml = format!("<{kind} name=\"{name}\">{children}</{kind}>");
    world.inline.add_xml(&xml);
}
