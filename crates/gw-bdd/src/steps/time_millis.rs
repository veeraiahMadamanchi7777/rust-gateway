//! The scenario's clock, finer than `time.rs`: moved by milliseconds
//! (SpikeArrest smoothing) or set to a UTC date and time (quota windows
//! that the documentation ties to the calendar).

use crate::GatewayWorld;
use cucumber::{given, when};
use gw_kit::civil_time::parse_date_time;
use std::time::Duration;

#[given(regex = r"^the clock advances (\d+) milliseconds?$")]
#[when(regex = r"^the clock advances (\d+) milliseconds?$")]
async fn advance_millis(world: &mut GatewayWorld, amount: u64) {
    let clock = &world.gw().await.clock;
    clock.advance(Duration::from_millis(amount));
}

/// `yyyy-MM-dd HH:mm:ss`, in UTC.
#[given(expr = "the clock is set to {string}")]
#[when(expr = "the clock is set to {string}")]
async fn set_clock(world: &mut GatewayWorld, text: String) {
    let time = parse_date_time(&text).expect("a date and time as yyyy-MM-dd HH:mm:ss");
    world.gw().await.clock.set(time);
}
