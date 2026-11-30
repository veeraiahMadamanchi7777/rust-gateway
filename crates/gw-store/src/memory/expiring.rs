use std::collections::HashMap;
use std::time::SystemTime;

/// A map whose entries stop existing at a set time. The caller passes
/// "now" (from the `Clock` port) on every call; this type never reads a
/// clock itself. Expired entries are swept out as the map grows.
pub(crate) struct ExpiringMap<V> {
    entries: HashMap<String, (V, SystemTime)>,
    sweep_at: usize,
}

const FIRST_SWEEP: usize = 1024;

impl<V> Default for ExpiringMap<V> {
    fn default() -> Self {
        ExpiringMap {
            entries: HashMap::new(),
            sweep_at: FIRST_SWEEP,
        }
    }
}

impl<V> ExpiringMap<V> {
    /// The entry, unless it has expired.
    pub fn get(&self, key: &str, now: SystemTime) -> Option<&V> {
        let (value, expires) = self.entries.get(key)?;
        (now < *expires).then_some(value)
    }

    pub fn get_mut(&mut self, key: &str, now: SystemTime) -> Option<&mut V> {
        let (value, expires) = self.entries.get_mut(key)?;
        (now < *expires).then_some(value)
    }

    pub fn insert(&mut self, key: &str, value: V, expires: SystemTime, now: SystemTime) {
        if self.entries.len() >= self.sweep_at {
            self.entries.retain(|_, (_, expires)| now < *expires);
            self.sweep_at = (self.entries.len() * 2).max(FIRST_SWEEP);
        }
        self.entries.insert(key.to_string(), (value, expires));
    }

    pub fn remove(&mut self, key: &str) {
        self.entries.remove(key);
    }

    pub fn remove_prefix(&mut self, prefix: &str) {
        self.entries.retain(|key, _| !key.starts_with(prefix));
    }
}
