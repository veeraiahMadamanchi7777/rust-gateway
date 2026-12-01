use gw_kit::{XPath, XValue, XmlDoc};

const DIRECTIONS: &str = r#"<Directions xmlns="urn:43BFF88D-D204-4427-B6BA-140AF393142F">
   <status>OK</status>
   <route>
      <summary>I-40 W</summary>
      <leg>
         <step mode="DRIVING">
            <duration><value>19</value><text>minutes</text></duration>
         </step>
         <step mode="WALKING">
            <duration><value>3</value><text>hours</text></duration>
         </step>
      </leg>
   </route>
</Directions>"#;

const COMPANY: &str = r#"<company><!-- staff -->
  <employee id="1" role="admin"><name>Ada</name><age>36</age></employee>
  <employee id="2"><name>Grace</name><age>45</age></employee>
  <employee id="3" role="dev"><name> Linus  T </name><age>29</age></employee>
</company>"#;

fn ns() -> Vec<(String, String)> {
    let uri = "urn:43BFF88D-D204-4427-B6BA-140AF393142F";
    vec![("dir".to_string(), uri.to_string())]
}

fn eval(xml: &str, xpath: &str) -> XValue {
    let doc = XmlDoc::parse(xml).expect("xml");
    XPath::compile(xpath, &ns()).expect(xpath).evaluate(&doc)
}

fn text(xml: &str, xpath: &str) -> String {
    eval(xml, xpath).text()
}

#[test]
fn apigee_documented_paths_with_a_namespace_prefix() {
    let step = "/dir:Directions/dir:route/dir:leg/dir:step";
    assert_eq!(text(DIRECTIONS, &format!("{step}/@mode")), "DRIVING");
    assert_eq!(
        text(DIRECTIONS, &format!("{step}/dir:duration/dir:value")),
        "19"
    );
    assert_eq!(
        text(DIRECTIONS, &format!("{step}/dir:duration/dir:text")),
        "minutes"
    );
    // An unprefixed name is in no namespace, so it does not match.
    assert!(eval(DIRECTIONS, "/Directions/status").is_empty_nodes());
    assert_eq!(text(DIRECTIONS, "/dir:*/dir:status"), "OK");
}

#[test]
fn predicates_by_position_attribute_and_value() {
    assert_eq!(text(COMPANY, "/company/employee[2]/name"), "Grace");
    assert_eq!(text(COMPANY, "/company/employee[@role='dev']/@id"), "3");
    assert_eq!(text(COMPANY, "/company/employee[age > 40]/name"), "Grace");
    assert_eq!(text(COMPANY, "/company/employee[last()]/@id"), "3");
    assert_eq!(
        text(COMPANY, "/company/employee[position() < 3][2]/@id"),
        "2"
    );
    assert_eq!(text(COMPANY, "(//employee)[3]/age"), "29");
    assert_eq!(text(COMPANY, "//employee[not(@role)]/name"), "Grace");
    assert_eq!(text(COMPANY, "//employee[@role and age < 30]/@id"), "3");
}

#[test]
fn node_sets_come_in_document_order_with_their_xml() {
    let found = eval(COMPANY, "//employee[3]/@id | //employee[1]/name | //@role");
    let nodes = found.nodes().expect("a node-set");
    let texts: Vec<&str> = nodes.iter().map(|n| n.text.as_str()).collect();
    assert_eq!(texts, ["admin", "Ada", "3", "dev"]);
    assert_eq!(nodes[1].xml, "<name>Ada</name>");
    let all = eval(COMPANY, "//*/@*");
    assert_eq!(all.nodes().map(<[_]>::len), Some(5));
}

#[test]
fn functions_numbers_and_booleans() {
    assert_eq!(eval(COMPANY, "count(//employee)"), XValue::Number(3.0));
    assert_eq!(eval(COMPANY, "sum(//age) div 2"), XValue::Number(55.0));
    assert_eq!(text(COMPANY, "sum(//age)"), "110");
    assert_eq!(
        text(COMPANY, "normalize-space(//employee[3]/name)"),
        "Linus T"
    );
    assert_eq!(
        text(COMPANY, "concat(name(/*), '-', local-name(//@id))"),
        "company-id"
    );
    assert_eq!(text(COMPANY, "substring('12345', 1.5, 2.6)"), "234");
    assert_eq!(text(COMPANY, "translate('bar','abc','ABC')"), "BAr");
    assert_eq!(text(COMPANY, "substring-after('a=b', '=')"), "b");
    assert_eq!(eval(COMPANY, "//age = 45"), XValue::Boolean(true));
    assert_eq!(eval(COMPANY, "//age != 45"), XValue::Boolean(true));
    assert_eq!(
        eval(COMPANY, "contains(//comment(), 'staff')"),
        XValue::Boolean(true)
    );
    assert_eq!(eval(COMPANY, "-(2 + 3) * 2 mod 4"), XValue::Number(-2.0));
    assert_eq!(
        text(COMPANY, "string-length(/company/employee/name/text())"),
        "3"
    );
    assert!(eval(COMPANY, "number('x')").number().is_nan());
}

#[test]
fn what_is_not_supported_fails_when_compiled() {
    let fails = |xpath: &str| XPath::compile(xpath, &ns()).expect_err(xpath);
    assert!(fails("/a/..").contains("parent"));
    assert!(fails("/a/ancestor::b").contains("ancestor"));
    assert!(fails("/a/following-sibling::b").contains("following-sibling"));
    assert!(fails("/x:a").contains("`x` is not declared"));
    assert!(fails("$v").contains("variable"));
    assert!(fails("id('a')").contains("id"));
    assert!(fails("count()").contains("argument"));
    fails("/a[");
    fails("/a b");
    assert!(fails("").contains("empty"));
    assert!(XmlDoc::parse("<a><b></a>").is_err());
    assert!(XmlDoc::parse("<!DOCTYPE a [<!ENTITY e 'x'>]><a>&e;</a>").is_err());
}
