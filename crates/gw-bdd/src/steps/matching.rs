//! What the backend received, checked against a regular expression given
//! in a docstring: for values that hold a time or another part that
//! changes from run to run.

use crate::GatewayWorld;
use cucumber::gherkin::Step;
use cucumber::then;

fn pattern(world: &GatewayWorld, step: &Step) -> regex::Regex {
    let text = world.docstring(step);
    regex::Regex::new(text.trim()).expect("a regular expression")
}

#[then("the backend received a request with a body matching:")]
async fn body_matching(world: &mut GatewayWorld, step: &Step) {
    let regex = pattern(world, step);
    let seen = world.gw().await.backend.last_request();
    let body = seen.expect("the backend received no request").content();
    assert!(regex.is_match(&body), "`{regex}` does not match {body:?}");
}

#[then(expr = "the backend received a request with a header {string} matching:")]
async fn header_matching(world: &mut GatewayWorld, name: String, step: &Step) {
    let regex = pattern(world, step);
    let seen = world.gw().await.backend.last_request();
    let request = seen.expect("the backend received no request");
    let value = request.headers.get(&name).unwrap_or_default().to_string();
    assert!(regex.is_match(&value), "`{regex}` does not match {value:?}");
}
