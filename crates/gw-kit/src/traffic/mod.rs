//! Traffic state: rate windows for SpikeArrest and Quota, cache keys,
//! the KVM read cache and per-instance values.

mod cache_key;
pub mod kvm_cache;
mod per_instance;
mod rate_window;

pub use cache_key::{CacheKeyBuilder, CacheScope};
pub use per_instance::PerInstance;
pub use rate_window::{RateWindow, WindowCount, WindowKind};
