//! Counters, a gauge and histograms, and families of them by label
//! values. Updating a series that exists takes a read lock and atomics.

use std::collections::HashMap;
use std::sync::atomic::{AtomicI64, AtomicU64, Ordering};
use std::sync::{Arc, RwLock};
use std::time::Duration;

#[derive(Default)]
pub struct Counter(AtomicU64);

impl Counter {
    pub fn inc(&self) {
        self.0.fetch_add(1, Ordering::Relaxed);
    }

    pub fn get(&self) -> u64 {
        self.0.load(Ordering::Relaxed)
    }
}

#[derive(Default)]
pub struct Gauge(AtomicI64);

impl Gauge {
    pub fn add(&self, by: i64) {
        self.0.fetch_add(by, Ordering::Relaxed);
    }

    pub fn get(&self) -> i64 {
        self.0.load(Ordering::Relaxed)
    }
}

/// Upper bounds of the latency buckets, in seconds.
pub const BUCKETS: [f64; 14] = [
    0.0005, 0.001, 0.0025, 0.005, 0.01, 0.025, 0.05, 0.1, 0.25, 0.5, 1.0, 2.5, 5.0, 10.0,
];

#[derive(Default)]
pub struct Histogram {
    /// Observations in each bucket alone (above the previous bound, at or
    /// under this one); the last is above every bound. One atomic add per
    /// observation; [`bucket_counts`](Self::bucket_counts) accumulates.
    buckets: [AtomicU64; 15],
    count: AtomicU64,
    micros: AtomicU64,
}

impl Histogram {
    pub fn observe(&self, value: Duration) {
        let seconds = value.as_secs_f64();
        let index = BUCKETS.partition_point(|bound| *bound < seconds);
        self.buckets[index].fetch_add(1, Ordering::Relaxed);
        self.count.fetch_add(1, Ordering::Relaxed);
        let micros = value.as_micros().min(u64::MAX as u128) as u64;
        self.micros.fetch_add(micros, Ordering::Relaxed);
    }

    pub fn count(&self) -> u64 {
        self.count.load(Ordering::Relaxed)
    }

    pub fn sum_seconds(&self) -> f64 {
        self.micros.load(Ordering::Relaxed) as f64 / 1e6
    }

    /// Observations at or under each bound of [`BUCKETS`] (cumulative).
    pub fn bucket_counts(&self) -> Vec<u64> {
        let mut total = 0;
        let bounded = &self.buckets[..BUCKETS.len()];
        let running = |bucket: &AtomicU64| {
            total += bucket.load(Ordering::Relaxed);
            total
        };
        bounded.iter().map(running).collect()
    }
}

const SEPARATOR: char = '\u{1f}';

/// One metric name with a series per combination of label values.
pub struct Family<T> {
    pub name: &'static str,
    pub help: &'static str,
    pub labels: &'static [&'static str],
    /// By the label values joined with [`SEPARATOR`]: one allocation per
    /// lookup instead of one per label.
    series: RwLock<HashMap<String, Arc<T>>>,
}

impl<T: Default> Family<T> {
    pub fn new(name: &'static str, help: &'static str, labels: &'static [&'static str]) -> Self {
        Family {
            name,
            help,
            labels,
            series: RwLock::default(),
        }
    }

    /// The series for these label values, made on first use.
    pub fn with(&self, values: &[&str]) -> Arc<T> {
        let key = values.join(&SEPARATOR.to_string());
        let known = self.series.read().unwrap_or_else(|e| e.into_inner());
        if let Some(series) = known.get(&key) {
            return series.clone();
        }
        drop(known);
        let mut all = self.series.write().unwrap_or_else(|e| e.into_inner());
        all.entry(key).or_default().clone()
    }

    /// Every series with its label values, in a stable order.
    pub fn all(&self) -> Vec<(Vec<String>, Arc<T>)> {
        let series = self.series.read().unwrap_or_else(|e| e.into_inner());
        let split =
            |key: &String| -> Vec<String> { key.split(SEPARATOR).map(str::to_string).collect() };
        let mut all: Vec<_> = series.iter().map(|(k, v)| (split(k), v.clone())).collect();
        all.sort_by(|a, b| a.0.cmp(&b.0));
        all
    }
}
