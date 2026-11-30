//! The names of the Quota policies built in this process. ResetQuota
//! uses it to tell a Quota policy that has not counted anything yet from
//! a name no Quota policy has (`InvalidRLPolicy`).

use std::collections::HashSet;
use std::sync::Mutex;

static BUILT: Mutex<Option<HashSet<String>>> = Mutex::new(None);

pub fn built(name: &str) {
    let mut names = BUILT.lock().unwrap_or_else(|e| e.into_inner());
    names
        .get_or_insert_with(HashSet::new)
        .insert(name.to_string());
}

pub fn is_built(name: &str) -> bool {
    let names = BUILT.lock().unwrap_or_else(|e| e.into_inner());
    names.as_ref().is_some_and(|names| names.contains(name))
}
