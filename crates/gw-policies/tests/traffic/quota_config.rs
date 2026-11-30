use crate::common::try_policy;

fn rejection(body: &str, kind: &str) -> String {
    let config = format!(r#"<Quota name="Q-1"{kind}>{body}</Quota>"#);
    try_policy(&config)
        .err()
        .expect("must be rejected")
        .to_string()
}

const BASE: &str = "<Allow count=\"1\"/><Interval>1</Interval><TimeUnit>hour</TimeUnit>";

#[test]
fn deployment_errors_carry_the_documented_names() {
    let allow = "<Allow count=\"1\"/>";
    let cases = [
        (
            format!("{allow}<Interval>0.1</Interval><TimeUnit>hour</TimeUnit>"),
            "",
            "InvalidQuotaInterval",
        ),
        (
            format!("{allow}<Interval>1</Interval><TimeUnit>eon</TimeUnit>"),
            "",
            "InvalidQuotaTimeUnit",
        ),
        (BASE.to_string(), " type=\"sliding\"", "InvalidQuotaType"),
        (
            format!("{BASE}<StartTime>7-16-2017 12:00:00</StartTime>"),
            " type=\"calendar\"",
            "InvalidStartTime",
        ),
        (
            format!("{BASE}<StartTime>2021-07-16 12:00:00</StartTime>"),
            " type=\"flexi\"",
            "StartTimeNotSupported",
        ),
    ];
    for (body, kind, expected) in cases {
        let message = rejection(&body, kind);
        assert!(message.contains(expected), "{expected}: {message}");
    }
}

#[test]
fn class_and_identifier_cannot_be_combined() {
    let body = "<Interval>1</Interval><TimeUnit>hour</TimeUnit><Identifier ref=\"a\"/>\
        <Allow><Class ref=\"b\"><Allow class=\"x\" count=\"1\"/></Class></Allow>";
    assert!(rejection(body, "").contains("Identifier"));
}
