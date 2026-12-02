//! What a gateway instance keeps for itself, across every deployment
//! snapshot it builds: counters no other instance sees, and state a
//! policy family keeps once per instance.

use crate::ports::CounterStore;
use std::any::{Any, TypeId};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

type Slot = Arc<dyn Any + Send + Sync>;

/// Made once per gateway instance and shared by its `Services`.
pub struct LocalState {
    counters: Arc<dyn CounterStore>,
    slots: Mutex<HashMap<TypeId, Slot>>,
}

impl LocalState {
    /// `counters` must be a store only this instance uses (in memory).
    pub fn new(counters: Arc<dyn CounterStore>) -> Self {
        LocalState {
            counters,
            slots: Mutex::default(),
        }
    }

    /// Counters no other instance sees, whatever store is configured.
    pub fn counters(&self) -> &Arc<dyn CounterStore> {
        &self.counters
    }

    /// The instance's one value of type `T`, made on first use.
    pub fn get<T: Any + Send + Sync>(&self, make: impl FnOnce() -> T) -> Arc<T> {
        let mut slots = self.slots.lock().unwrap_or_else(|e| e.into_inner());
        let slot = slots
            .entry(TypeId::of::<T>())
            .or_insert_with(|| Arc::new(make()));
        slot.clone()
            .downcast::<T>()
            .expect("a slot holds the type it is keyed by")
    }
}
