use gw_core::ports::CounterStore;
use gw_core::Services;
use std::sync::{Arc, Mutex, Weak};

/// State a policy family keeps once per running gateway rather than once
/// per deployment snapshot (snapshots are rebuilt on every change, and a
/// test process runs many gateways). The gateway is recognised by its
/// counter store, which lives as long as it does.
/// A gateway's counter store and the state kept for that gateway.
type Slot<T> = (Weak<dyn CounterStore>, Arc<T>);

pub struct PerInstance<T> {
    slots: Mutex<Vec<Slot<T>>>,
}

impl<T> Default for PerInstance<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T> PerInstance<T> {
    pub const fn new() -> Self {
        PerInstance {
            slots: Mutex::new(Vec::new()),
        }
    }

    /// The state of the gateway `services` belongs to, made on first use.
    pub fn of(&self, services: &Services, make: impl FnOnce(&Services) -> T) -> Arc<T> {
        let owner = Arc::downgrade(&services.counters);
        let mut slots = self.slots.lock().unwrap_or_else(|e| e.into_inner());
        slots.retain(|(known, _)| known.strong_count() > 0);
        if let Some((_, state)) = slots.iter().find(|(known, _)| known.ptr_eq(&owner)) {
            return state.clone();
        }
        let state = Arc::new(make(services));
        slots.push((owner, state.clone()));
        state
    }
}
