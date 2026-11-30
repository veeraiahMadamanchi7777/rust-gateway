mod common;
use common::{example, scratch};
use gw_bundle::{convert, load_bundle, BundleSource, DirSource, ElementSource, Format};
use gw_bundle::{XmlSource, YamlSource};
use std::fs;

#[test]
fn xml_to_yaml_to_xml_round_trips_to_the_same_element_trees() {
    for name in ["weatherapi", "security-sharedflow"] {
        let yaml_dir = scratch(&format!("rt-yaml-{name}"));
        let xml_dir = scratch(&format!("rt-xml-{name}"));
        convert(example(name), Format::Yaml, &yaml_dir).unwrap();
        convert(&yaml_dir, Format::Xml, &xml_dir).unwrap();

        let before = DirSource::new(example(name)).read().unwrap();
        let middle = DirSource::new(&yaml_dir).read().unwrap();
        let after = DirSource::new(&xml_dir).read().unwrap();
        assert_eq!(before.files.len(), after.files.len());
        assert!(middle.files.keys().all(|path| path.ends_with(".yaml")));
        for (path, bytes) in &before.files {
            let original = XmlSource
                .parse(std::str::from_utf8(bytes).unwrap())
                .unwrap();
            let yaml = &middle.files[&path.replace(".xml", ".yaml")];
            let back = &after.files[path];
            assert_eq!(
                YamlSource
                    .parse(std::str::from_utf8(yaml).unwrap())
                    .unwrap(),
                original
            );
            assert_eq!(
                XmlSource.parse(std::str::from_utf8(back).unwrap()).unwrap(),
                original
            );
        }
    }
}

#[test]
fn convert_copies_resources_untouched_and_keeps_the_bundle_directory() {
    let source = scratch("convert-src");
    let out = scratch("convert-out");
    convert(example("weatherapi"), Format::Xml, &source).unwrap();
    let stylesheet = "<xsl:stylesheet xmlns:xsl=\"http://www.w3.org/1999/XSL/Transform\"/>";
    fs::create_dir_all(source.join("apiproxy/resources/xsl")).unwrap();
    fs::write(source.join("apiproxy/resources/xsl/strip.xml"), stylesheet).unwrap();

    let written = convert(&source, Format::Yaml, &out).unwrap();
    assert!(out.join("apiproxy/weatherapi.yaml").is_file());
    assert!(out.join("apiproxy/policies/SA-RateLimit.yaml").is_file());
    assert!(!out.join("apiproxy/policies/SA-RateLimit.xml").exists());
    let copied = fs::read_to_string(out.join("apiproxy/resources/xsl/strip.xml")).unwrap();
    assert_eq!(copied, stylesheet);
    assert!(written.contains(&out.join("apiproxy/resources/xsl/strip.xml")));

    let converted = load_bundle(&out).unwrap();
    assert_eq!(converted.content, load_bundle(&source).unwrap().content);
}
