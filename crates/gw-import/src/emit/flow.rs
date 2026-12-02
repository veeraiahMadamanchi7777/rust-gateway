//! Flows and steps as elements, shared by proxy endpoints, target
//! endpoints and shared flows.

use crate::node::{leaf, Node};
use crate::place::{Sides, Step};

/// `<Step><Name>..</Name><Condition>..</Condition></Step>`.
pub fn step(step: &Step) -> Node {
    let mut node = Node::new("Step");
    node.push(leaf("Name", &step.name));
    if let Some(condition) = &step.condition {
        node.push(leaf("Condition", condition));
    }
    node
}

/// `<Request>` or `<Response>` holding `steps`.
pub fn side(name: &str, steps: &[Step]) -> Node {
    let mut node = Node::new(name);
    for each in steps {
        node.push(step(each));
    }
    node
}

/// A `<PreFlow>`, `<PostFlow>` or `<Flow>` with both sides.
pub fn flow(tag: &str, name: &str, sides: &Sides) -> Node {
    let mut node = Node::new(tag);
    node.attr("name", name);
    node.push(side("Request", &sides.request));
    node.push(side("Response", &sides.response));
    node
}

/// A PreFlow running `pre` on the request and a PostFlow running `post`
/// on the response, as Apigee's tooling writes them.
pub fn pre_and_post(pre: &[Step], post: &[Step]) -> (Node, Node) {
    let pre = Sides {
        request: pre.to_vec(),
        response: Vec::new(),
    };
    let post = Sides {
        request: Vec::new(),
        response: post.to_vec(),
    };
    (
        flow("PreFlow", "PreFlow", &pre),
        flow("PostFlow", "PostFlow", &post),
    )
}
