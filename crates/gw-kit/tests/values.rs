//! RefOrValue, the fault catalog, text encodings, JSONPath and dates.

use gw_core::{Element, Value};
use gw_kit::civil_time::{civil_from_days, days_from_civil, parse_date_time, parse_time_of_day};
use gw_kit::{decode_bytes, encode_bytes, normalize_name, ElementReader, JsonPath, RefOrValue};
use std::collections::HashMap;
use std::time::{Duration, UNIX_EPOCH};

gw_kit::fault_catalog! { "policies.ratelimit" =>
    VIOLATION: SpikeArrestViolation, 429, "Spike arrest violation. Allowed rate : {0}";
}

fn rate(reference: Option<&str>, text: &str) -> Element {
    let mut rate = Element::new("Rate");
    rate.text = text.into();
    rate.attrs
        .extend(reference.map(|r| ("ref".to_string(), r.to_string())));
    Element {
        name: "Policy".into(),
        children: vec![rate],
        ..Default::default()
    }
}

#[test]
fn ref_wins_when_the_variable_is_set_and_the_literal_otherwise() {
    let element = rate(Some("limit"), "10");
    let reader = ElementReader::new("P-1", &element);
    let value = RefOrValue::<u64>::read(&reader, "Rate").unwrap().unwrap();
    let mut vars: HashMap<String, Value> = HashMap::new();
    assert_eq!(value.resolve(&vars), Some(10));
    vars.insert("limit".into(), Value::from("25"));
    assert_eq!(value.resolve(&vars), Some(25));
    vars.insert("limit".into(), Value::from("many"));
    assert_eq!(
        value.resolve(&vars),
        Some(10),
        "an unusable variable falls back"
    );
    assert_eq!(value.resolve_strict(&vars), Err("many".to_string()));
    assert_eq!(value.reference(), Some("limit"));
}

#[test]
fn an_unparseable_literal_is_a_config_error_and_a_missing_element_is_none() {
    let element = rate(None, "ten");
    let reader = ElementReader::new("P-1", &element);
    assert!(RefOrValue::<u64>::read(&reader, "Rate").is_err());
    assert_eq!(RefOrValue::<u64>::read(&reader, "Other").unwrap(), None);
}

#[test]
fn a_fault_spec_builds_the_fault_apigee_documents() {
    let fault = VIOLATION.fault("SA-1", &["10ps"]);
    assert_eq!(fault.name, "SpikeArrestViolation");
    assert_eq!(fault.code, "policies.ratelimit.SpikeArrestViolation");
    assert_eq!(fault.status, 429);
    assert_eq!(fault.message, "Spike arrest violation. Allowed rate : 10ps");
    assert_eq!(fault.policy.as_deref(), Some("SA-1"));
}

#[test]
fn text_encodings_round_trip() {
    let bytes = b"Secret123";
    assert_eq!(encode_bytes("hex", bytes), "536563726574313233");
    assert_eq!(
        decode_bytes("base16", "536563726574313233").as_deref(),
        Some(&bytes[..])
    );
    assert_eq!(
        decode_bytes("base64", "U2VjcmV0MTIz").as_deref(),
        Some(&bytes[..])
    );
    assert_eq!(
        decode_bytes("utf8", "Secret123").as_deref(),
        Some(&bytes[..])
    );
    assert_eq!(decode_bytes("hex", "xyz"), None);
    assert_eq!(normalize_name("Base-16"), "base16");
}

#[test]
fn json_path_selects_values() {
    let document = serde_json::json!({
        "store": {"book": [{"author": "Ada", "price": 8}, {"author": "Grace"}], "name": "x"}
    });
    let select = |path: &str| -> Vec<String> {
        let found = JsonPath::parse(path).unwrap().select(&document);
        found.into_iter().map(|v| v.to_string()).collect()
    };
    assert_eq!(select("$.store.book[*].author"), [r#""Ada""#, r#""Grace""#]);
    assert_eq!(select("$.store.book[0].price"), ["8"]);
    assert_eq!(select("$['store']['name']"), [r#""x""#]);
    assert_eq!(select("$..author"), [r#""Ada""#, r#""Grace""#]);
    assert!(select("$.store.missing").is_empty());
    assert!(JsonPath::parse("store.book").is_err());
}

#[test]
fn civil_dates_convert_both_ways() {
    assert_eq!(days_from_civil(1970, 1, 1), 0);
    assert_eq!(days_from_civil(2024, 2, 29), 19_782);
    assert_eq!(civil_from_days(19_782), (2024, 2, 29));
    let parsed = parse_date_time("2024-01-01 00:00:30").unwrap();
    assert_eq!(parsed, UNIX_EPOCH + Duration::from_secs(1_704_067_230));
    assert_eq!(parse_date_time("7-16-2017 12:00:00"), None);
    assert_eq!(parse_time_of_day("14:30:00"), Some((14, 30, 0)));
    assert_eq!(parse_time_of_day("14:61:00"), None);
}
