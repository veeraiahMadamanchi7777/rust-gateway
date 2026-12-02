//! What a route may have beyond a path prefix, verbs and hosts: a path
//! pattern (`/orders/{id}`, `/**`) and a destination of its own (a URL,
//! or none when its policies answer).

use super::routes::{Endpoint, Reached};
use crate::model::{Destination, Route};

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

/// The URL a route's own target calls, before the path and query that
/// follow it; `None` for a route that uses the API's upstream or none.
pub fn own_url(route: &Route) -> Option<&str> {
    match &route.destination {
        Destination::Url(url) => Some(url),
        Destination::Upstream | Destination::Answered => None,
    }
}
