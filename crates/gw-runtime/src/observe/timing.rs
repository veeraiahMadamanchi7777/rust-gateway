//! Times requests from the observer's side. The engine reports events,
//! not durations, so an observer that wants them keeps one of these: it
//! remembers when each request in flight was last heard of and when its
//! backend call was sent and answered (`FlowObserver::target_started`,
//! `target_responded`).

use gw_core::MessageContext;
use std::collections::HashMap;
use std::sync::Mutex;
use std::time::{Duration, Instant};

const SHARDS: usize = 16;

struct Flight {
    started: Instant,
    last: Instant,
    /// When the backend call was sent, while it is under way.
    sent: Option<Instant>,
    /// When the backend call began and ended, once it has.
    target: Option<(Instant, Instant)>,
    /// The status the backend answered with.
    target_status: Option<u16>,
}

impl Flight {
    fn new(now: Instant) -> Self {
        Flight {
            started: now,
            last: now,
            sent: None,
            target: None,
            target_status: None,
        }
    }
}

/// What one event says about time.
pub struct Tick {
    /// True for the first event of a request.
    pub first: bool,
    /// Time since the request's previous event: how long the step ran.
    pub elapsed: Duration,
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
    /// The status the backend answered with; `None` when the request
    /// never reached it.
    pub target_status: Option<u16>,
}

#[derive(Default)]
pub struct Flights {
    shards: [Mutex<HashMap<u64, Flight>>; SHARDS],
}

impl Flights {
    fn shard(&self, id: u64) -> &Mutex<HashMap<u64, Flight>> {
        &self.shards[id as usize % SHARDS]
    }

    /// Run `f` on the request's flight, starting one when it is new.
    fn with<T>(&self, ctx: &MessageContext, f: impl FnOnce(&mut Flight, Instant, bool) -> T) -> T {
        let (id, now) = (ctx.id(), Instant::now());
        let mut flights = self.shard(id).lock().unwrap_or_else(|e| e.into_inner());
        let first = !flights.contains_key(&id);
        let flight = flights.entry(id).or_insert_with(|| Flight::new(now));
        f(flight, now, first)
    }

    /// Note an event of the request `ctx` belongs to.
    pub fn tick(&self, ctx: &MessageContext) -> Tick {
        self.with(ctx, |flight, now, first| {
            let elapsed = now.duration_since(flight.last);
            flight.last = now;
            Tick { first, elapsed }
        })
    }

    /// The backend call is being sent.
    pub fn target_sent(&self, ctx: &MessageContext) {
        self.with(ctx, |flight, now, _| {
            flight.sent = Some(now);
            flight.last = now;
        });
    }

    /// The backend answered; how long it took, when its sending was seen.
    pub fn target_answered(&self, ctx: &MessageContext) -> Option<Duration> {
        self.with(ctx, |flight, now, _| {
            flight.target_status = Some(ctx.response().status);
            let sent = flight.sent.take()?;
            flight.target = Some((sent, now));
            flight.last = now;
            Some(now.duration_since(sent))
        })
    }

    /// Forget the request and return its times; `None` when no event of
    /// it was ever seen.
    pub fn finish(&self, ctx: &MessageContext) -> Option<Summary> {
        let (id, now) = (ctx.id(), Instant::now());
        let mut flights = self.shard(id).lock().unwrap_or_else(|e| e.into_inner());
        let flight = flights.remove(&id)?;
        let total = now.duration_since(flight.started);
        let target_status = flight.target_status;
        Some(match flight.target {
            None => Summary {
                total,
                request_processing: total,
                target_status,
                ..Summary::default()
            },
            Some((sent, answered)) => Summary {
                total,
                target: Some(answered.duration_since(sent)),
                request_processing: sent.duration_since(flight.started),
                response_processing: now.duration_since(answered),
                target_status,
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

    #[test]
    fn the_target_is_timed_from_its_events_only() {
        let flights = Flights::default();
        let mut ctx = MessageContext::new(gw_core::Message::default());
        flights.tick(&ctx);
        ctx.enter_stage(gw_core::FlowStage::TargetResponse);
        flights.tick(&ctx);
        assert!(flights.finish(&ctx).unwrap().target.is_none());
        flights.tick(&ctx);
        flights.target_sent(&ctx);
        assert!(flights.target_answered(&ctx).is_some());
        assert!(flights.finish(&ctx).unwrap().target.is_some());
    }
}
