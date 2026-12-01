//! What the gateway had to do to keep its snapshot current.

use crate::GatewayWorld;
use cucumber::then;

/// Bundle archives unzipped and parsed since the gateway started.
#[then(regex = r"^the gateway has parsed (\d+) bundle archives?$")]
async fn parsed(world: &mut GatewayWorld, expected: u64) {
    let found = world.gw().await.instance.loader.bundles_parsed();
    assert_eq!(found, expected, "bundle archives parsed");
}
