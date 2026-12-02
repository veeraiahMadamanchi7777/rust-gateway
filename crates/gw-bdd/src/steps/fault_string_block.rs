//! The fault string of the last response, written as a docstring: for a
//! string holding both kinds of quotes, which a quoted step parameter
//! cannot carry.

use crate::json::{at, shown};
use crate::GatewayWorld;
use cucumber::gherkin::Step;
use cucumber::then;

#[then("the fault string is:")]
fn fault_string_block(world: &mut GatewayWorld, step: &Step) {
    let expected = world.docstring(step);
    let document = world.last_response().json();
    assert_eq!(
        shown(at(&document, "fault.faultstring")),
        expected.trim_end()
    );
}
