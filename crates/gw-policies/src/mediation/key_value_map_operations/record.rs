//! How a key value map is stored: see [`gw_domain::kvm_record`], the
//! one place that knows the shape. The policy reads each entry as a name
//! and its values.

use gw_domain::kvm_record::{KvmEntry, KvmRecord};
use serde_json::Value as Json;

/// One key of a map with its values.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub name: String,
    pub values: Vec<String>,
}

pub fn entries(body: &Json) -> Vec<Entry> {
    let record = KvmRecord::parse(body);
    let entry = |e: KvmEntry| Entry {
        values: e.values(),
        name: e.name,
    };
    record.entry.into_iter().map(entry).collect()
}

pub fn body(map: &str, entries: &[Entry]) -> Json {
    let entry = |e: &Entry| KvmEntry::with_values(&e.name, e.values.clone());
    KvmRecord::new(map, entries.iter().map(entry).collect()).to_json()
}
