//! Debug sessions: while one is open, every request's flows and steps are
//! recorded and handed to it when the request ends.

use gw_core::{Fault, FlowObserver, MessageContext};
use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TraceKind {
    FlowEntered,
    StepSkipped,
    StepExecuted,
    StepFaulted,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TraceEvent {
    pub kind: TraceKind,
    /// The flow or policy name.
    pub name: String,
    /// `PROXY_REQ_FLOW`, `TARGET_REQ_FLOW`, `TARGET_RESP_FLOW` or `PROXY_RESP_FLOW`.
    pub stage: String,
    /// The fault name, for a step that faulted.
    pub fault: Option<String>,
}

/// One request as a debug session saw it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Transaction {
    pub message_id: String,
    pub proxy: String,
    pub verb: String,
    pub uri: String,
    pub status: u16,
    pub events: Vec<TraceEvent>,
}

struct Session {
    /// Only requests to this proxy are kept, when set.
    proxy: Option<String>,
    transactions: Vec<Transaction>,
}

#[derive(Default)]
pub struct TraceObserver {
    active: AtomicUsize,
    sessions: Mutex<HashMap<String, Session>>,
    /// Events of requests in flight, by message id.
    /// Events of the requests in flight, by context id (`messageid` can be
    /// overwritten by a bundle).
    open: Mutex<HashMap<u64, Vec<TraceEvent>>>,
}

impl TraceObserver {
    pub fn start_session(&self, id: &str, proxy: Option<&str>) {
        let session = Session {
            proxy: proxy.map(str::to_string),
            transactions: Vec::new(),
        };
        let mut sessions = self.sessions.lock().unwrap();
        sessions.insert(id.to_string(), session);
        self.active.store(sessions.len(), Ordering::Relaxed);
    }

    /// The requests recorded so far.
    pub fn transactions(&self, id: &str) -> Vec<Transaction> {
        let sessions = self.sessions.lock().unwrap();
        sessions
            .get(id)
            .map(|s| s.transactions.clone())
            .unwrap_or_default()
    }

    /// Close the session and return what it recorded.
    pub fn stop_session(&self, id: &str) -> Vec<Transaction> {
        let mut sessions = self.sessions.lock().unwrap();
        let session = sessions.remove(id);
        self.active.store(sessions.len(), Ordering::Relaxed);
        session.map(|s| s.transactions).unwrap_or_default()
    }

    fn record(&self, ctx: &MessageContext, kind: TraceKind, name: &str, fault: Option<&Fault>) {
        if self.active.load(Ordering::Relaxed) == 0 {
            return;
        }
        let event = TraceEvent {
            kind,
            name: name.to_string(),
            stage: ctx.info().stage.map_or("", |s| s.name()).to_string(),
            fault: fault.map(|f| f.name.clone()),
        };
        let mut open = self.open.lock().unwrap();
        open.entry(ctx.id()).or_default().push(event);
    }
}

impl FlowObserver for TraceObserver {
    fn flow_entered(&self, ctx: &MessageContext, flow: &str) {
        self.record(ctx, TraceKind::FlowEntered, flow, None);
    }

    fn step_skipped(&self, ctx: &MessageContext, policy: &str) {
        self.record(ctx, TraceKind::StepSkipped, policy, None);
    }

    fn step_finished(&self, ctx: &MessageContext, policy: &str, result: Result<(), &Fault>) {
        match result {
            Ok(()) => self.record(ctx, TraceKind::StepExecuted, policy, None),
            Err(fault) => self.record(ctx, TraceKind::StepFaulted, policy, Some(fault)),
        }
    }

    fn request_finished(&self, ctx: &MessageContext) {
        let Some(events) = self.open.lock().unwrap().remove(&ctx.id()) else {
            return;
        };
        let info = ctx.info();
        let transaction = Transaction {
            message_id: info.message_id.clone(),
            proxy: info.proxy.clone(),
            verb: ctx.request.verb.clone(),
            uri: ctx.request.uri(),
            status: ctx.response.status,
            events,
        };
        let mut sessions = self.sessions.lock().unwrap();
        let wanted = |s: &&mut Session| s.proxy.as_ref().is_none_or(|p| p == &transaction.proxy);
        for session in sessions.values_mut().filter(wanted) {
            session.transactions.push(transaction.clone());
        }
    }
}
