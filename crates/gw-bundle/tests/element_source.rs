use gw_bundle::{ElementSource, XmlSource, YamlSource};
use gw_core::Element;

fn xml(text: &str) -> Element {
    XmlSource.parse(text).expect("xml parses")
}

fn yaml(text: &str) -> Element {
    YamlSource.parse(text).expect("yaml parses")
}

#[test]
fn xml_gives_names_attributes_trimmed_text_and_children() {
    let el =
        xml(r#"<Step enabled="true"> <Name> Verify </Name><Condition>a = 1</Condition></Step>"#);
    assert_eq!(el.name, "Step");
    assert_eq!(el.attr("enabled"), Some("true"));
    assert_eq!(el.child_text("Name"), Some("Verify"));
    assert_eq!(el.children.len(), 2);
}

#[test]
fn xml_reads_cdata_as_text() {
    let el = xml("<Payload><![CDATA[{\"a\": \"<b>\"}]]></Payload>");
    assert_eq!(el.text, "{\"a\": \"<b>\"}");
}

#[test]
fn malformed_xml_is_an_error() {
    assert!(XmlSource.parse("<A><B></A>").is_err());
}

#[test]
fn yaml_file_is_a_single_key_map_of_root_name_to_body() {
    let el = yaml("SpikeArrest:\n  name: SA-1\n  enabled: true\n  Rate: 30ps\n");
    assert_eq!(
        el,
        xml(r#"<SpikeArrest name="SA-1" enabled="true"><Rate>30ps</Rate></SpikeArrest>"#)
    );
    assert!(YamlSource.parse("A: 1\nB: 2\n").is_err());
    assert!(YamlSource.parse("- A\n").is_err());
}

#[test]
fn yaml_lowercase_scalar_keys_are_attributes_except_log_level() {
    let el = yaml("Policy:\n  name: p\n  logLevel: INFO\n  Timeout: 30\n");
    assert_eq!(el.attrs, vec![("name".to_string(), "p".to_string())]);
    assert_eq!(el.child_text("logLevel"), Some("INFO"));
    assert_eq!(el.child_text("Timeout"), Some("30"));
}

#[test]
fn yaml_text_key_carries_text_beside_attributes() {
    let el = yaml("Header:\n  name: Accept\n  _text: application/json\n");
    assert_eq!(
        el,
        xml(r#"<Header name="Accept">application/json</Header>"#)
    );
}

#[test]
fn yaml_lists_are_repeated_elements_and_null_is_an_empty_element() {
    let el = yaml("Request:\n  Step:\n    - Name: A\n    - Name: B\n  Response:\n");
    let expected =
        xml("<Request><Step><Name>A</Name></Step><Step><Name>B</Name></Step><Response/></Request>");
    assert_eq!(el, expected);
}

#[test]
fn element_to_yaml_round_trips_awkward_content() {
    let source = r#"<Root name="r" enabled="true" count="007">
        <Empty/>
        <Flag>true</Flag>
        <Number>42</Number>
        <Padded>0042</Padded>
        <Float>1.0</Float>
        <Null>null</Null>
        <Tilde>~</Tilde>
        <Json>{"a": [1, 2]}</Json>
        <Colon>key: value # not a comment</Colon>
        <lower>text in a lowercase element</lower>
        <logLevel>INFO</logLevel>
        <Mixed kind="m">text<Inner/></Mixed>
        <Item>one</Item>
        <Item id="2">two</Item>
        <Item/>
        <Xml Version="1"/>
        <Lines>first
second</Lines>
    </Root>"#;
    let original = xml(source);
    let rendered = YamlSource.render(&original);
    assert_eq!(yaml(&rendered), original, "yaml was:\n{rendered}");
}

#[test]
fn element_to_yaml_is_the_one_to_one_mapping() {
    let el = xml(r#"<Step enabled="true"><Name>A</Name><Tag/><Tag k="v">t</Tag></Step>"#);
    let expected = "Step:\n  enabled: true\n  Name: A\n  Tag:\n  - null\n  - k: v\n    _text: t\n";
    assert_eq!(YamlSource.render(&el), expected);
}

#[test]
fn element_to_xml_round_trips() {
    let original = xml(r#"<A x="1 &amp; 2"><B>&lt;tag&gt;</B><C/></A>"#);
    assert_eq!(xml(&XmlSource.render(&original)), original);
}
