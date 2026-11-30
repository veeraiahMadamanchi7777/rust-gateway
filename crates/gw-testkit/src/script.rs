use std::collections::VecDeque;
use std::sync::{Mutex, MutexGuard};

/// What a fake has been told to answer and what it has been asked:
/// queued replies used once each in order, a fallback for when the queue
/// is empty, and a log of every request.
pub(crate) struct Script<Request, Reply> {
    state: Mutex<State<Request, Reply>>,
}

struct State<Request, Reply> {
    queued: VecDeque<Reply>,
    fallback: Reply,
    seen: Vec<Request>,
}

impl<Request: Clone, Reply: Clone> Script<Request, Reply> {
    pub fn new(fallback: Reply) -> Self {
        let state = State {
            queued: VecDeque::new(),
            fallback,
            seen: Vec::new(),
        };
        Script {
            state: Mutex::new(state),
        }
    }

    fn lock(&self) -> MutexGuard<'_, State<Request, Reply>> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub fn queue(&self, reply: Reply) {
        self.lock().queued.push_back(reply);
    }

    pub fn set_fallback(&self, reply: Reply) {
        self.lock().fallback = reply;
    }

    /// Logs the request and picks its reply.
    pub fn answer(&self, request: Request) -> Reply {
        let mut state = self.lock();
        state.seen.push(request);
        let fallback = state.fallback.clone();
        state.queued.pop_front().unwrap_or(fallback)
    }

    pub fn seen(&self) -> Vec<Request> {
        self.lock().seen.clone()
    }
}
