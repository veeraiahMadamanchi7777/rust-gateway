//! The table of what each policy reads (`gw_policies::supported`).

use gw_core::{Element, PolicyRegistry};
use gw_policies::supported::{of, unread};

fn child(name: &str) -> Element {
    Element::new(name)
}

#[test]
fn every_registered_policy_has_an_entry() {
    let mut registry = PolicyRegistry::default();
    gw_policies::register_all(&mut registry);
    let missing: Vec<&str> = registry.kinds().filter(|k| of(k).is_none()).collect();
    assert!(
        missing.is_empty(),
        "add these to crates/gw-policies/src/supported/: {missing:?}"
    );
}

#[test]
fn an_element_and_an_attribute_the_policy_does_not_read_are_named() {
    let mut rate = child("Rate");
    rate.attrs.push(("ref".into(), "r".into()));
    rate.attrs.push(("unit".into(), "x".into()));
    let mut policy = child("SpikeArrest");
    policy.attrs.push(("name".into(), "SA".into()));
    policy.children = vec![child("DisplayName"), rate, child("Burst")];
    let found = unread(&policy).unwrap();
    assert_eq!(found, ["SpikeArrest/Rate@unit", "SpikeArrest/Burst"]);
}

#[test]
fn a_policy_kind_without_an_entry_is_not_checked() {
    assert!(unread(&child("NoSuchPolicy")).is_none());
}
