//! Things that happen after the response: a call the flow did not wait
//! for (ServiceCallout without `<Response>`, PostClientFlow). The step
//! waits for it, up to two seconds.

use crate::GatewayWorld;
use cucumber::then;
use std::time::Duration;

#[then(regex = r"^the backend eventually receives (\d+) requests?$")]
async fn eventually_receives(world: &mut GatewayWorld, expected: usize) {
    let mut seen = 0;
    for _ in 0..200 {
        seen = world.gw().await.backend.requests().len();
        if seen >= expected {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    assert_eq!(seen, expected, "requests received by the backend");
}
