//! The debug sessions this process created: what was asked for (Apigee's
//! `DebugSession`) and where it records (a session of the gateway's
//! `TraceObserver`, named by environment, proxy, revision and session).

use std::collections::BTreeMap;
use std::sync::Mutex;

#[derive(Debug, Clone)]
pub struct DebugSession {
    pub name: String,
    pub validity: i64,
    pub count: i64,
    pub tracesize: i64,
    /// Seconds; the session ends this long after it was created.
    pub timeout: i64,
    pub created_ms: i64,
    /// The condition a request must meet to be recorded, as given.
    pub filter: Option<String>,
}

impl DebugSession {
    /// Whether the session's timeout has passed at `now_ms`.
    pub fn expired(&self, now_ms: i64) -> bool {
        now_ms > self.created_ms + self.timeout * 1000
    }
}

/// Sessions by revision deployment (`env/api/rev`), then by name.
#[derive(Default)]
pub struct DebugStore {
    sessions: Mutex<BTreeMap<String, BTreeMap<String, DebugSession>>>,
}

/// The `TraceObserver` session of a debug session.
pub fn trace_id(revision: &str, name: &str) -> String {
    format!("{revision}/{name}")
}

impl DebugStore {
    /// False when the name is taken.
    pub fn insert(&self, revision: &str, session: DebugSession) -> bool {
        let mut all = self.sessions.lock().unwrap();
        let of_revision = all.entry(revision.to_string()).or_default();
        if of_revision.contains_key(&session.name) {
            return false;
        }
        of_revision.insert(session.name.clone(), session);
        true
    }

    pub fn get(&self, revision: &str, name: &str) -> Option<DebugSession> {
        let all = self.sessions.lock().unwrap();
        all.get(revision).and_then(|s| s.get(name)).cloned()
    }

    pub fn of_revision(&self, revision: &str) -> Vec<DebugSession> {
        let all = self.sessions.lock().unwrap();
        all.get(revision)
            .map(|s| s.values().cloned().collect())
            .unwrap_or_default()
    }
}
