use gw_bundle::{ElementSource, XmlSource, YamlSource};

const POLICY: &str = r#"<AssignMessage name="AM-1">
  <Set>
    <Payload contentType="text/xml" note="a > b">
      <root>
        <e1>one</e1><e2 a='1'/><e1>two</e1>
        <!-- kept --><![CDATA[<raw>]]>
      </root>
    </Payload>
  </Set>
</AssignMessage>"#;

const RAW: &str = "<root>
        <e1>one</e1><e2 a='1'/><e1>two</e1>
        <!-- kept --><![CDATA[<raw>]]>
      </root>";

fn payload(element: &gw_core::Element) -> &gw_core::Element {
    element.child("Set").unwrap().child("Payload").unwrap()
}

#[test]
fn xml_keeps_the_inner_text_of_a_payload_with_child_elements() {
    let policy = XmlSource.parse(POLICY).unwrap();
    assert_eq!(payload(&policy).raw.as_deref(), Some(RAW));
    assert_eq!(payload(&policy).children[0].children.len(), 3);
    assert_eq!(policy.raw, None, "only content elements keep raw text");
}

#[test]
fn a_text_payload_needs_no_raw_content() {
    let policy = XmlSource
        .parse(r#"<Set><Payload>{"a": "<![CDATA[<b>]]>"}</Payload></Set>"#)
        .unwrap();
    let payload = policy.child("Payload").unwrap();
    assert_eq!(payload.raw, None);
    assert_eq!(payload.text, r#"{"a": "<b>"}"#);
}

#[test]
fn raw_content_survives_yaml_and_xml_round_trips() {
    let policy = XmlSource.parse(POLICY).unwrap();
    let yaml = YamlSource.render(&policy);
    assert!(yaml.contains("_raw:"), "{yaml}");
    let from_yaml = YamlSource.parse(&yaml).unwrap();
    assert_eq!(from_yaml, policy);
    let xml = XmlSource.render(&from_yaml);
    assert!(xml.contains(RAW), "{xml}");
    assert_eq!(XmlSource.parse(&xml).unwrap(), policy);
}

#[test]
fn hand_written_yaml_gives_raw_content_and_the_tree_it_stands_for() {
    let yaml = "Payload:\n  contentType: text/xml\n  _raw: |\n    <a>1</a>\n    <b/>\n";
    let payload = YamlSource.parse(yaml).unwrap();
    assert_eq!(payload.raw.as_deref(), Some("<a>1</a>\n<b/>"));
    assert_eq!(payload.child_text("a"), Some("1"));
    assert!(YamlSource.parse("Payload:\n  _raw: '<a>'\n").is_err());
}
