//! Packing a bundle directory into the zip archive Apigee tooling uploads.

use gw_bundle::{load_from, zip_directory, BundleKind, ZipSource};
use std::path::Path;

fn example(name: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../examples")
        .join(name)
}

#[test]
fn a_packed_proxy_directory_loads_from_its_zip() {
    let bytes = zip_directory(example("weatherapi")).unwrap();
    let bundle = load_from(&ZipSource::from_bytes(bytes)).unwrap();
    assert_eq!(bundle.kind(), BundleKind::ApiProxy);
    assert_eq!(bundle.name(), "weatherapi");
    assert!(bundle.policies().contains_key("VA-VerifyKey"));
}

#[test]
fn the_bundle_directory_itself_can_be_given() {
    let bytes = zip_directory(example("security-sharedflow/sharedflowbundle")).unwrap();
    let bundle = load_from(&ZipSource::from_bytes(bytes)).unwrap();
    assert_eq!(bundle.kind(), BundleKind::SharedFlow);
}

#[test]
fn a_directory_without_a_bundle_is_an_error() {
    let empty = std::env::temp_dir().join(format!("gw-pack-{}", std::process::id()));
    std::fs::create_dir_all(&empty).unwrap();
    assert!(zip_directory(&empty).is_err());
}
