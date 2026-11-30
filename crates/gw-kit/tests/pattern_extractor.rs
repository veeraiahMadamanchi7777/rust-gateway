use gw_kit::{PatternExtractor, PatternStyle};

fn pairs(found: Option<Vec<(String, String)>>) -> Vec<(String, String)> {
    found.expect("the pattern should match")
}

#[test]
fn a_path_pattern_captures_one_segment_per_name() {
    let p = PatternExtractor::new("/accounts/{id}/orders/{order}", false, PatternStyle::Path)
        .unwrap();
    let found = pairs(p.extract("/accounts/12/orders/abc"));
    assert_eq!(
        found,
        vec![("id".into(), "12".into()), ("order".into(), "abc".into())]
    );
    assert!(p.extract("/accounts/12/34/orders/abc").is_none());
    assert_eq!(p.names(), ["id", "order"]);
}

#[test]
fn a_text_pattern_captures_around_literal_text() {
    let p = PatternExtractor::new("Bearer {token}", false, PatternStyle::Text).unwrap();
    assert_eq!(
        pairs(p.extract("Bearer abc.def/ghi")),
        vec![("token".into(), "abc.def/ghi".into())]
    );
    assert!(p.extract("bearer abc").is_none(), "case matters by default");
}

#[test]
fn ignore_case_applies_to_the_literal_parts_only() {
    let p = PatternExtractor::new("Bearer {token}", true, PatternStyle::Text).unwrap();
    assert_eq!(
        pairs(p.extract("BEARER AbC")),
        vec![("token".into(), "AbC".into())]
    );
}

#[test]
fn wildcards_and_regex_characters_in_the_pattern_are_handled() {
    let p = PatternExtractor::new("/a/*/c/{x}.json", false, PatternStyle::Path).unwrap();
    assert_eq!(
        pairs(p.extract("/a/b/c/7.json")),
        vec![("x".into(), "7".into())]
    );
    assert!(p.extract("/a/b/c/7xjson").is_none());
    let deep = PatternExtractor::new("/a/**/{x}", false, PatternStyle::Path).unwrap();
    assert_eq!(
        pairs(deep.extract("/a/b/c/d")),
        vec![("x".into(), "d".into())]
    );
}
