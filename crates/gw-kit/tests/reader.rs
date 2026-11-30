use gw_core::{Element, Value};
use gw_kit::ElementReader;
use std::collections::HashMap;

fn el(name: &str, text: &str) -> Element {
    Element {
        name: name.into(),
        text: text.into(),
        ..Default::default()
    }
}

fn spike_arrest() -> Element {
    let mut identifier = Element::new("Identifier");
    identifier
        .attrs
        .push(("ref".into(), "request.header.id".into()));
    Element {
        name: "SpikeArrest".into(),
        children: vec![
            el("Rate", "30ps"),
            el("UseEffectiveCount", "TRUE"),
            el("Weight", "abc"),
            el("Msg", "id={id}"),
            identifier,
        ],
        ..Default::default()
    }
}

#[test]
fn reads_typed_fields_with_defaults() {
    let element = spike_arrest();
    let r = ElementReader::new("SA-1", &element);
    assert_eq!(r.text("Rate"), Some("30ps"));
    assert_eq!(r.text("Missing"), None);
    assert_eq!(r.required("Rate").unwrap(), "30ps");
    assert!(r.bool("UseEffectiveCount", false).unwrap());
    assert!(r.bool("Missing", true).unwrap());
    assert_eq!(
        r.child("Identifier").unwrap().attr("ref"),
        Some("request.header.id")
    );
    let vars: HashMap<String, Value> = [("id".to_string(), Value::from("7"))].into();
    assert_eq!(r.template("Msg").unwrap().unwrap().render(&vars), "id=7");
}

#[test]
fn errors_name_the_policy_and_the_element() {
    let element = spike_arrest();
    let r = ElementReader::new("SA-1", &element);
    let missing = r.required("Interval").unwrap_err().to_string();
    assert!(
        missing.contains("SA-1") && missing.contains("<Interval>"),
        "{missing}"
    );
    let bad_number = r.integer("Weight").unwrap_err().to_string();
    assert!(
        bad_number.contains("<Weight>") && bad_number.contains("abc"),
        "{bad_number}"
    );
    assert_eq!(r.integer("Missing").unwrap(), None);
    assert!(r.bool("Rate", false).is_err(), "30ps is not a boolean");
}
