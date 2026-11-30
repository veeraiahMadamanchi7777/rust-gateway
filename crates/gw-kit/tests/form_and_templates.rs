use gw_core::Value;
use gw_expr::Template;
use gw_kit::{form, render_strict};
use std::collections::HashMap;

#[test]
fn form_bodies_are_decoded_and_encoded() {
    let pairs = form::decode("name=Jane+Doe&city=S%C3%A3o%20Paulo&empty=&flag");
    assert_eq!(
        pairs,
        vec![
            ("name".to_string(), "Jane Doe".to_string()),
            ("city".to_string(), "São Paulo".to_string()),
            ("empty".to_string(), String::new()),
            ("flag".to_string(), String::new()),
        ]
    );
    assert_eq!(
        form::encode(&[("a b".into(), "1&2".into()), ("c".into(), "é".into())]),
        "a+b=1%262&c=%C3%A9"
    );
    assert!(form::decode("").is_empty());
}

#[test]
fn strict_rendering_names_the_first_unresolved_variable() {
    let vars: HashMap<String, Value> = [("a".to_string(), Value::from("1"))].into();
    let ok = Template::parse("x={a} y={b:none}").unwrap();
    assert_eq!(render_strict(&ok, &vars).unwrap(), "x=1 y=none");
    let bad = Template::parse("x={a} y={missing.var}").unwrap();
    assert_eq!(render_strict(&bad, &vars).unwrap_err(), "missing.var");
}
