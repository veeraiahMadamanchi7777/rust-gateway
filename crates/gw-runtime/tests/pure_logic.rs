//! Direct tests for rules that are easy to get subtly wrong.

use gw_runtime::router::BasePath;
use gw_runtime::target::balancer::{Balancer, Candidate, LeastConnections, RoundRobin, Weighted};
use gw_runtime::target::{CodeSet, TargetServer};

#[test]
fn a_base_path_matches_whole_segments_only() {
    let base = BasePath::parse("/v1/orders");
    assert_eq!(base.suffix("/v1/orders"), Some(""));
    assert_eq!(base.suffix("/v1/orders/"), Some("/"));
    assert_eq!(base.suffix("/v1/orders/7/lines"), Some("/7/lines"));
    assert_eq!(base.suffix("/v1/orders7"), None);
    assert_eq!(base.suffix("/v1"), None);
    assert_eq!(base.suffix("/V1/orders"), None);
}

#[test]
fn a_wildcard_segment_matches_exactly_one_non_empty_segment() {
    let base = BasePath::parse("/team/*/members");
    assert_eq!(base.suffix("/team/blue/members"), Some(""));
    assert_eq!(base.suffix("/team/blue/members/9"), Some("/9"));
    assert_eq!(base.suffix("/team/members"), None);
    assert_eq!(base.suffix("/team//members"), None);
    assert_eq!(base.suffix("/team/a/b/members"), None);
}

#[test]
fn the_root_base_path_matches_everything() {
    let root = BasePath::parse("/");
    assert_eq!(root.suffix("/"), Some(""));
    assert_eq!(root.suffix("/anything/at/all"), Some("/anything/at/all"));
}

#[test]
fn longer_base_paths_rank_higher_and_literals_beat_wildcards() {
    let rank = |path: &str| BasePath::parse(path).rank();
    assert!(rank("/a/b") > rank("/a"));
    assert!(rank("/a/b") > rank("/a/*"));
    assert!(rank("/a/*") > rank("/a"));
    assert!(rank("/a") > rank("/"));
}

fn candidates(specs: &[(usize, u32, usize)]) -> Vec<Candidate> {
    let candidate = |&(index, weight, active)| Candidate {
        index,
        weight,
        active,
    };
    specs.iter().map(candidate).collect()
}

fn picks(balancer: &dyn Balancer, from: &[Candidate], count: usize) -> Vec<usize> {
    (0..count).map(|_| balancer.pick(from).unwrap()).collect()
}

#[test]
fn round_robin_cycles_and_adapts_when_a_server_leaves() {
    let balancer = RoundRobin::default();
    let all = candidates(&[(0, 1, 0), (1, 1, 0), (2, 1, 0)]);
    assert_eq!(picks(&balancer, &all, 4), [0, 1, 2, 0]);
    let without_first = candidates(&[(1, 1, 0), (2, 1, 0)]);
    let next = picks(&balancer, &without_first, 4);
    assert_eq!(next.iter().filter(|i| **i == 1).count(), 2);
    assert_eq!(balancer.pick(&[]), None);
}

#[test]
fn weighted_follows_the_weights_and_treats_zero_as_one() {
    let balancer = Weighted::default();
    let all = candidates(&[(0, 1, 0), (1, 3, 0), (2, 0, 0)]);
    let chosen = picks(&balancer, &all, 10);
    let count = |index: usize| chosen.iter().filter(|i| **i == index).count();
    assert_eq!((count(0), count(1), count(2)), (2, 6, 2));
    assert_eq!(balancer.pick(&[]), None);
}

#[test]
fn least_connections_picks_the_idlest_server() {
    let balancer = LeastConnections;
    assert_eq!(
        balancer.pick(&candidates(&[(0, 1, 4), (1, 1, 1), (2, 1, 3)])),
        Some(1)
    );
    assert_eq!(balancer.pick(&candidates(&[(0, 1, 2), (1, 1, 2)])), Some(0));
    assert_eq!(balancer.pick(&[]), None);
}

#[test]
fn code_sets_read_ranges_and_single_codes() {
    let codes = CodeSet::parse("1xx, 2xx,3xx,404").unwrap();
    assert!(codes.contains(100) && codes.contains(204) && codes.contains(399));
    assert!(codes.contains(404));
    assert!(!codes.contains(400) && !codes.contains(500));
    assert!(CodeSet::parse("2yy").is_err());
}

#[test]
fn a_target_server_reads_apigees_json_with_strings_or_bare_values() {
    let bare =
        serde_json::json!({"name": "t1", "host": "a.example.com", "port": 8080, "isEnabled": true});
    let server = TargetServer::from_json(&bare).unwrap();
    assert_eq!(server.base_url(), "http://a.example.com:8080");
    let strings = serde_json::json!({
        "name": "t2", "host": "b.example.com", "port": "8443", "isEnabled": "false",
        "protocol": "HTTP", "sSLInfo": {"enabled": "true"}
    });
    let server = TargetServer::from_json(&strings).unwrap();
    assert_eq!(server.base_url(), "https://b.example.com:8443");
    assert!(!server.enabled);
    assert!(TargetServer::from_json(&serde_json::json!({"name": "t3"})).is_err());
}

#[test]
fn payload_limits_are_10m_by_default_and_between_10m_and_30m() {
    use gw_runtime::limits::{parse_limit, DEFAULT_LIMIT};
    assert_eq!(parse_limit("x", None), Ok(DEFAULT_LIMIT));
    assert_eq!(parse_limit("x", Some("30M")), Ok(30 * 1024 * 1024));
    assert!(parse_limit("x", Some("9M")).is_err());
    assert!(parse_limit("x", Some("31M")).is_err());
    assert!(parse_limit("x", Some("big")).is_err());
}
