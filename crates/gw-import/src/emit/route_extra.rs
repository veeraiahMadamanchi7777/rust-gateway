//! What a route may have beyond a path prefix, verbs and hosts: a path
//! pattern (`/orders/{id}`, `/**`) and a destination of its own (a URL,
//! or none when its policies answer).

use super::routes::{Endpoint, Reached};
use crate::model::{Destination, Route};
use crate::node::{leaf, Node};
use crate::place::Step;

/// The condition on the path after the base path. The root pattern `/`
/// also takes the base path itself, which leaves an empty suffix.
pub fn pattern_condition(pattern: &str) -> String {
    let matches = format!("proxy.pathsuffix MatchesPath \"{pattern}\"");
    match pattern {
        "/" => format!("({matches} or proxy.pathsuffix = \"\")"),
        _ => format!("({matches})"),
    }
}

/// How specific a pattern is, segment by segment: a literal segment
/// beats a parameter, which beats `**`. A route without a pattern ranks
/// below every route with one.
pub fn pattern_rank(route: &Route) -> Vec<u8> {
    let Some(pattern) = &route.pattern else {
        return Vec::new();
    };
    let rank = |segment: &str| match segment {
        "**" => 1,
        s if s == "*" || (s.starts_with('{') && s.ends_with('}')) => 2,
        _ => 3,
    };
    let mut ranks: Vec<u8> = pattern
        .split('/')
        .filter(|s| !s.is_empty())
        .map(rank)
        .collect();
    ranks.insert(0, 1);
    ranks
}

/// The target endpoint of a route with a URL of its own: named after the
/// first route of the endpoint that goes to the same URL.
pub fn own_target(endpoint: &Endpoint, reached: &Reached) -> String {
    let same = |r: &&Reached| r.route.destination == reached.route.destination;
    let first = endpoint.routes.iter().find(same).unwrap_or(reached);
    let name: String = first
        .route
        .name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    format!("to-{name}")
}

/// The URL of a route's own target endpoint, before the path and query
/// that follow it (for a URL built at call time, its scheme and host);
/// `None` for a route that uses the API's upstream or none.
pub fn own_url(route: &Route) -> Option<String> {
    match &route.destination {
        Destination::Url(url) => Some(url.clone()),
        Destination::Template(template) => {
            let (scheme, rest) = template.split_once("://")?;
            let host = rest.split(['/', '?']).next().unwrap_or_default();
            Some(format!("{scheme}://{host}"))
        }
        Destination::Upstream | Destination::Answered => None,
    }
}

/// The prefix of the variables a route's path parameters are kept in.
const PARAMETERS: &str = "pathparam";

fn policy(kind: &str, name: String) -> Node {
    let mut node = Node::new(kind);
    node.attr("continueOnError", "false")
        .attr("enabled", "true")
        .attr("name", &name);
    node.push(leaf("DisplayName", name));
    node
}

/// The policies of a route's own target endpoint: for a URL built at
/// call time, the path parameters into variables (`pathparam.id`) and
/// `target.url` from the template; then the route's own, request side
/// first.
pub fn own_target_policies(target: &str, route: &Route) -> Vec<Node> {
    let mut policies = template_policies(target, route);
    let own = &route.target_policies;
    policies.extend(own.request.iter().chain(&own.response).cloned());
    policies
}

fn template_policies(target: &str, route: &Route) -> Vec<Node> {
    let Destination::Template(template) = &route.destination else {
        return Vec::new();
    };
    let mut policies = Vec::new();
    let pattern = route.pattern.as_deref().unwrap_or("/");
    if template.contains('{') {
        let mut extract = policy("ExtractVariables", format!("ExtractVariables-{target}"));
        extract.push(leaf("Source", "request"));
        extract.push(leaf("VariablePrefix", PARAMETERS));
        let path = extract.path("URIPath/Pattern");
        path.attr("ignoreCase", "false").text(pattern);
        extract.push(leaf("IgnoreUnresolvedVariables", "true"));
        policies.push(extract);
    }
    let mut assign = policy("AssignMessage", format!("AssignMessage-{target}-url"));
    let variable = assign.child("AssignVariable");
    variable.push(leaf("Name", "target.url"));
    variable.push(leaf(
        "Template",
        template.replace('{', &format!("{{{PARAMETERS}.")),
    ));
    assign.push(leaf("IgnoreUnresolvedVariables", "true"));
    policies.push(assign);
    policies
}

/// The steps of those policies: the target endpoint's PreFlow request,
/// and its PostFlow response.
pub fn own_target_steps(target: &str, route: &Route) -> (Vec<Step>, Vec<Step>) {
    let step = |p: &Node| Step {
        name: p.attribute("name").unwrap_or_default().to_string(),
        condition: None,
    };
    let own = &route.target_policies;
    let request = template_policies(target, route)
        .into_iter()
        .chain(own.request.clone());
    let request = request.map(|p| step(&p)).collect();
    (request, own.response.iter().map(step).collect())
}
