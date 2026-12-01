//! Keeping a value of the last management API reply for later steps, as
//! `${name}`: an app id or a developer id the gateway generated.

use crate::json::{at, shown};
use crate::GatewayWorld;
use cucumber::{given, then, when};

#[given(expr = "the management API JSON at {string} is kept as {string}")]
#[when(expr = "the management API JSON at {string} is kept as {string}")]
#[then(expr = "the management API JSON at {string} is kept as {string}")]
fn keep_management(world: &mut GatewayWorld, path: String, name: String) {
    let reply = world.management.as_ref();
    let (_, body) = reply.expect("the management API was not called yet");
    world.vars.insert(name, shown(at(body, &path)));
}
