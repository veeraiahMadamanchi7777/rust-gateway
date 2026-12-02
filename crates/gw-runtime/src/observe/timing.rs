//! Times requests from the observer's side. The engine reports events,
//! not durations, so an observer that wants them keeps one of these: it
//! remembers when each request in flight was last heard of.

use super::text;
use gw_core::MessageContext;
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

const SHARDS: usize = 16;
const TARGET_REQUEST: &str = "TARGET_REQ_FLOW";
const TARGET_RESPONSE: &str = "TARGET_RESP_FLOW";

struct Flight {
    started: Instant,
    last: Instant,
    in_target_request: bool,
    /// When the backend call began and ended, once it has.
    target: Option<(Instant, Instant)>,
}

/// What one event says about time.
pub struct Tick {
    /// True for the first event of a request.
    pub first: bool,
    /// Time since the request's previous event: how long the step ran.
    pub elapsed: Duration,
    /// Set by the event that follows the backend's answer.
    pub target: Option<Duration>,
}

/// The times of a finished request.
#[derive(Debug, Clone, Copy, Default)]
pub struct Summary {
    pub total: Duration,
    pub target: Option<Duration>,
    /// From arrival to the backend call (the whole request when there
    /// was none), and from the backend's answer to the end.
    pub request_processing: Duration,
    pub response_processing: Duration,
}

#[derive(Default)]
pub struct Flights {
    shards: [Mutex<HashMap<u64, Flight>>; SHARDS],
}

impl Flights {
    fn shard(&self, id: u64) -> &Mutex<HashMap<u64, Flight>> {
        &self.shards[id as usize % SHARDS]
    }

    /// Note an event of the request `ctx` belongs to.
    pub fn tick(&self, ctx: &MessageContext) -> Tick {
        let (id, now) = (ctx.id(), Instant::now());
        let stage = text(ctx, "gateway.flow.stage");
        let mut flights = self.shard(id).lock().unwrap_or_else(|e| e.into_inner());
        let first = !flights.contains_key(&id);
        let flight = flights.entry(id).or_insert(Flight {
            started: now,
            last: now,
            in_target_request: false,
            target: None,
        });
        let elapsed = now.duration_since(flight.last);
        let answered = flight.in_target_request && stage == TARGET_RESPONSE;
        if answered {
            flight.target = Some((flight.last, now));
        }
        flight.in_target_request = stage == TARGET_REQUEST;
        flight.last = now;
        Tick {
            first,
            elapsed,
            target: answered.then_some(elapsed),
        }
    }

    /// Forget the request and return its times; `None` when no event of
    /// it was ever seen.
    pub fn finish(&self, ctx: &MessageContext) -> Option<Summary> {
        let (id, now) = (ctx.id(), Instant::now());
        let mut flights = self.shard(id).lock().unwrap_or_else(|e| e.into_inner());
        let flight = flights.remove(&id)?;
        let total = now.duration_since(flight.started);
        Some(match flight.target {
            None => Summary {
                total,
                request_processing: total,
                ..Summary::default()
            },
            Some((sent, answered)) => Summary {
                total,
                target: Some(answered.duration_since(sent)),
                request_processing: sent.duration_since(flight.started),
                response_processing: now.duration_since(answered),
            },
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn in_flight(flights: &Flights) -> usize {
        flights.shards.iter().map(|s| s.lock().unwrap().len()).sum()
    }

    #[test]
    fn a_request_that_overwrites_messageid_is_still_forgotten() {
        let flights = Flights::default();
        let mut ctx = MessageContext::new(gw_core::Message::default());
        ctx.set("messageid", "runtime-id");
        flights.tick(&ctx);
        ctx.set("messageid", "bundle-id");
        flights.tick(&ctx);
        assert!(flights.finish(&ctx).is_some());
        assert_eq!(in_flight(&flights), 0, "an entry leaked");
    }
}
