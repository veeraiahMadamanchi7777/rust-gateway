//! End-to-end: a gateway wired as `rust-gateway run` wires it, driven over
//! real HTTP through its traffic port and its management API.

mod binary;
mod keys;
mod live_changes;
mod shared_redis;
mod support;
mod weather;
