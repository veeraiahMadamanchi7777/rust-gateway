//! The target endpoint of a Lambda invocation: the keys from the
//! encrypted key value map into the variables `<AwsSigV4>` reads, the
//! JavaScript step that builds the Lambda proxy event and makes the
//! request the Invoke API call (in the PreFlow, after the route rule
//! has chosen this target by the request's own verb and path), and the
//! one that turns the function's result into the response (PostFlow).
//! The same for every Lambda target: what differs per method is read from
//! the `lambda.*` variables the method's flow sets.

use super::integration::Read;
use super::lambda_report::{ENTRIES, KVM};
use crate::model::{Route, TargetPolicies, AWS_KEY_VARIABLES};
use crate::node::{leaf, Node};

fn policy(kind: &str, name: &str) -> Node {
    let mut node = Node::new(kind);
    node.attr("continueOnError", "false")
        .attr("enabled", "true")
        .attr("name", name);
    node.push(leaf("DisplayName", name));
    node
}

fn keys() -> Node {
    let mut node = policy(
        "KeyValueMapOperations",
        &format!("KeyValueMapOperations-{KVM}"),
    );
    node.attr("mapIdentifier", KVM);
    node.push(leaf("Scope", "environment"));
    for (entry, variable) in ENTRIES.iter().zip(AWS_KEY_VARIABLES) {
        let get = node.child("Get");
        get.attr("assignTo", variable);
        get.path("Key/Parameter").text(*entry);
    }
    node
}

fn script(name: &str) -> Node {
    let mut node = policy("Javascript", &format!("Javascript-{name}"));
    node.attr("timeLimit", "1000");
    node.push(leaf("ResourceURL", format!("jsc://{name}.js")));
    node
}

fn policies() -> TargetPolicies {
    TargetPolicies {
        request: vec![keys(), script("lambda-event")],
        response: vec![script("lambda-result")],
    }
}

/// The route of a method whose integration invokes Lambda: signed, with
/// the steps above. The Invoke API's own errors reach the result step
/// (`success.codes`), which answers them as AWS does a failed invocation.
pub fn signed(mut route: Route, read: &Read) -> Route {
    if read.invoked.is_none() {
        return route;
    }
    route.signing = read.signing();
    let codes = ("success.codes".into(), "1xx,2xx,3xx,4xx,5xx".into());
    route.target_properties = vec![codes];
    route.target_policies = policies();
    route
}
