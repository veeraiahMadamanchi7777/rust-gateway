//! Moving the scenario's clock by milliseconds, for behaviour documented
//! in intervals shorter than a second (SpikeArrest smoothing).

use crate::GatewayWorld;
use cucumber::{given, when};
use std::time::Duration;

#[given(regex = r"^the clock advances (\d+) milliseconds?$")]
#[when(regex = r"^the clock advances (\d+) milliseconds?$")]
async fn advance_millis(world: &mut GatewayWorld, amount: u64) {
    world
        .gw()
        .await
        .clock
        .advance(Duration::from_millis(amount));
}
