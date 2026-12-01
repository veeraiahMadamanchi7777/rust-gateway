//! `rust-gateway convert`: the inline bundle rewritten in the other
//! format before it is deployed, to show that nothing is lost on the way.

use super::bundles::deploy;
use crate::GatewayWorld;
use cucumber::given;
use gw_bundle::{convert, Format};

/// `<formats>` is `YAML` or `YAML and back to XML`.
#[given(
    regex = r#"^the inline bundle is converted to (YAML|YAML and back to XML) and deployed to "([^"]*)"$"#
)]
async fn converted_and_deployed(world: &mut GatewayWorld, formats: String, env: String) {
    let dir = world.gw().await.dir.path().to_path_buf();
    let source = world.inline.write(&dir);
    let mut bundle = dir.join("converted-yaml");
    convert(&source, Format::Yaml, &bundle).expect("the bundle converts to YAML");
    if formats.ends_with("XML") {
        let back = dir.join("converted-xml");
        convert(&bundle, Format::Xml, &back).expect("the bundle converts back to XML");
        bundle = back;
    }
    deploy(world, bundle, &env).await;
    if let Some(Err(reason)) = &world.deployment {
        panic!("the deployment was refused: {reason}");
    }
    world.inline = Default::default();
}
