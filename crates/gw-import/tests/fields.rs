//! `Fields`: what was read, what is at a default, what is reported.

use gw_import::fields::Fields;
use serde_json::json;

#[test]
fn a_field_not_read_is_reported() {
    let mut fields = Fields::new(&json!({"origins": ["a"], "private_network": true}));
    fields.strings("origins");
    assert_eq!(fields.unread(), vec!["private_network".to_string()]);
    assert_eq!(
        fields.unread_notes(),
        vec!["`private_network` was not translated"]
    );
}

#[test]
fn a_field_at_its_declared_default_or_null_is_not_reported() {
    let config = json!({"key_in_body": false, "anonymous": null, "protocols": ["http", "https"]});
    let mut fields = Fields::new(&config);
    fields.defaults(&[
        ("key_in_body", "false"),
        ("protocols", r#"["http","https"]"#),
    ]);
    assert!(fields.unread().is_empty());
}

#[test]
fn a_field_away_from_its_default_is_reported() {
    let mut fields = Fields::new(&json!({"key_in_body": true}));
    fields.defaults(&[("key_in_body", "false")]);
    assert_eq!(fields.unread(), vec!["key_in_body".to_string()]);
}

#[test]
fn a_field_of_the_wrong_type_is_a_problem_and_reads_as_absent() {
    let mut fields = Fields::new(&json!({"minute": "many"}));
    assert_eq!(fields.int("minute"), None);
    assert_eq!(fields.problems(), ["`minute` is not a whole number"]);
}

#[test]
fn covered_fields_are_not_reported() {
    let mut fields = Fields::new(&json!({"id": "x", "tags": ["a"]}));
    fields.covered(&["id", "tags"]);
    assert!(fields.unread().is_empty());
}
