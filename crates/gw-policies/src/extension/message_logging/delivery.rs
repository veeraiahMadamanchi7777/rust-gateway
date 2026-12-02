//! The buffer between a policy and its destination. The policy puts a
//! framed line in the buffer and returns; a background task writes the
//! lines out. A request never waits for a log to be written, and a
//! destination that is down or slow only loses log lines.

use super::destination::Destination;
use super::transport::Writer;
use super::TlsSetup;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};
use tokio::sync::mpsc::{self, Receiver, Sender};

/// Lines waiting to be written; further ones are dropped.
const CAPACITY: usize = 2500;
/// How long one write (connecting included) may take.
const WRITE_TIMEOUT: Duration = Duration::from_secs(5);
/// At most one line on standard error per destination in this time.
const REPORT_EVERY: Duration = Duration::from_secs(60);

pub struct Buffer {
    destination: Arc<Destination>,
    policy: String,
    sender: OnceLock<Sender<String>>,
    dropped: AtomicU64,
}

/// Says on standard error that logging is failing, without flooding it.
struct Reporter {
    policy: String,
    last: Option<Instant>,
}

impl Reporter {
    fn report(&mut self, problem: &str) {
        if self.last.is_none_or(|at| at.elapsed() >= REPORT_EVERY) {
            eprintln!("MessageLogging[{}]: {problem}", self.policy);
            self.last = Some(Instant::now());
        }
    }
}

/// Runs until the policy is dropped (its deployment replaced) and the
/// buffer is empty.
async fn deliver(
    link: (Arc<Destination>, Arc<TlsSetup>),
    policy: String,
    mut lines: Receiver<String>,
) {
    let (destination, tls) = link;
    let mut writer = Writer::new(tls);
    let mut reporter = Reporter { policy, last: None };
    while let Some(line) = lines.recv().await {
        let write = writer.write(&destination, &line);
        let problem = match tokio::time::timeout(WRITE_TIMEOUT, write).await {
            Ok(Ok(())) => continue,
            Ok(Err(error)) => format!("a log message was not written: {error}"),
            Err(_) => "a log message was not written: timed out".to_string(),
        };
        writer.close().await;
        reporter.report(&problem);
    }
    writer.close().await;
}

impl Buffer {
    pub fn new(policy: &str, destination: Arc<Destination>) -> Self {
        Buffer {
            destination,
            policy: policy.to_string(),
            sender: OnceLock::new(),
            dropped: AtomicU64::new(0),
        }
    }

    /// Queue a line for delivery. Never waits: when the buffer is full
    /// the line is dropped. `tls` is used by the first call only.
    pub fn push(&self, line: String, tls: impl FnOnce() -> Arc<TlsSetup>) {
        let sender = self.sender.get_or_init(|| {
            let (sender, lines) = mpsc::channel(CAPACITY);
            let link = (self.destination.clone(), tls());
            tokio::spawn(deliver(link, self.policy.clone(), lines));
            sender
        });
        if sender.try_send(line).is_err() {
            // Said for the first dropped line and every thousandth after.
            let dropped = self.dropped.fetch_add(1, Ordering::Relaxed) + 1;
            if dropped % 1000 == 1 {
                let policy = &self.policy;
                eprintln!("MessageLogging[{policy}]: the buffer is full; {dropped} dropped");
            }
        }
    }
}
