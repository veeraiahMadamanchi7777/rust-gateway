//! Debug sessions: while one is open, every request's flows and steps are
//! recorded and handed to it when the request ends. A session with a
//! filter keeps only the requests its condition holds for, evaluated
//! against the request as the client sent it (before the first step).

use gw_core::{Fault, FlowObserver, MessageContext};
use gw_expr::Condition;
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
    /// Only requests this condition holds for are kept, when set.
    filter: Option<Condition>,
    transactions: Vec<Transaction>,
}

/// A request in flight: its events, and the sessions whose filter held
/// for it.
#[derive(Default)]
struct Open {
    events: Vec<TraceEvent>,
    sessions: Vec<String>,
}

#[derive(Default)]
pub struct TraceObserver {
    active: AtomicUsize,
    sessions: Mutex<HashMap<String, Session>>,
    /// Requests in flight, by context id (`messageid` can be overwritten
    /// by a bundle).
    open: Mutex<HashMap<u64, Open>>,
}

impl TraceObserver {
    pub fn start_session(&self, id: &str, proxy: Option<&str>) {
        self.start_filtered_session(id, proxy, None);
    }

    /// As [`TraceObserver::start_session`], keeping only the requests
    /// `filter` holds for.
    pub fn start_filtered_session(&self, id: &str, proxy: Option<&str>, filter: Option<Condition>) {
        let session = Session {
            proxy: proxy.map(str::to_string),
            filter,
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
        let entry = open.entry(ctx.id()).or_insert_with(|| Open {
            events: Vec::new(),
            sessions: self.wanting(ctx),
        });
        entry.events.push(event);
    }

    /// The sessions whose filter holds for the request.
    fn wanting(&self, ctx: &MessageContext) -> Vec<String> {
        let sessions = self.sessions.lock().unwrap();
        let holds = |s: &Session| s.filter.as_ref().is_none_or(|f| f.evaluate(ctx));
        let wanting = sessions.iter().filter(|(_, s)| holds(s));
        wanting.map(|(id, _)| id.clone()).collect()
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
        let Some(Open {
            events,
            sessions: ids,
        }) = self.open.lock().unwrap().remove(&ctx.id())
        else {
            return;
        };
        let info = ctx.info();
        let transaction = Transaction {
            message_id: info.message_id.clone(),
            proxy: info.proxy.clone(),
            verb: ctx.request.verb.clone(),
            uri: ctx.request.uri(),
            status: ctx.response().status,
            events,
        };
        let mut sessions = self.sessions.lock().unwrap();
        let wanted = |s: &Session| s.proxy.as_ref().is_none_or(|p| p == &transaction.proxy);
        for id in ids {
            match sessions.get_mut(&id) {
                Some(session) if wanted(session) => session.transactions.push(transaction.clone()),
                _ => {}
            }
        }
    }
}
