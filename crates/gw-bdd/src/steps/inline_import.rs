//! Import the inline bundle as a new revision without deploying it, for
//! the management calls that look at a revision before it is deployed.

use crate::GatewayWorld;
use cucumber::given;

/// A pass-through proxy that runs no policy.
#[given(expr = "a proxy {string} with base path {string}")]
fn plain_proxy(world: &mut GatewayWorld, name: String, base_path: String) {
    world.inline.pass_through(&name, &base_path, "", "");
}

#[given("the inline bundle is imported")]
async fn inline_is_imported(world: &mut GatewayWorld) {
    let dir = world.gw().await.dir.path().to_path_buf();
    let name = world.inline.name.clone().unwrap_or_else(|| "inline".into());
    let bundle = world.inline.write(&dir);
    let zip = gw_bundle::zip_directory(bundle).expect("the bundle zips");
    let mgmt = &world.gw().await.mgmt;
    let (status, body) = mgmt.import("apis", &name, zip).await.expect("import");
    assert_eq!(status, 200, "import refused: {body}");
    world.inline = Default::default();
}
