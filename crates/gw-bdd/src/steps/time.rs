//! The scenario's clock. It starts at the real time and stands still
//! until a step moves it, so rate and expiry scenarios are exact.

use crate::GatewayWorld;
use cucumber::{given, when};
use std::time::Duration;

#[given(regex = r"^the clock advances (\d+) (second|minute|hour|day)s?$")]
#[when(regex = r"^the clock advances (\d+) (second|minute|hour|day)s?$")]
async fn advance(world: &mut GatewayWorld, amount: u64, unit: String) {
    let seconds = match unit.as_str() {
        "second" => 1,
        "minute" => 60,
        "hour" => 3_600,
        _ => 86_400,
    };
    let by = Duration::from_secs(amount * seconds);
    world.gw().await.clock.advance(by);
}
