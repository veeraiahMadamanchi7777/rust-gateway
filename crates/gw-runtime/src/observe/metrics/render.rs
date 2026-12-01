//! The Prometheus text exposition format, version 0.0.4.

use super::series::{Counter, Family, Histogram, BUCKETS};
use std::fmt::Write;

pub const CONTENT_TYPE: &str = "text/plain; version=0.0.4";

fn escape(value: &str) -> String {
    let value = value.replace('\\', "\\\\").replace('"', "\\\"");
    value.replace('\n', "\\n")
}

/// `{a="1",b="2"}`, or nothing when there are no labels.
fn labels(names: &[&str], values: &[String], extra: Option<(&str, &str)>) -> String {
    let pairs = names.iter().copied().zip(values.iter().map(String::as_str));
    let pairs: Vec<String> = pairs
        .chain(extra)
        .map(|(name, value)| format!("{name}=\"{}\"", escape(value)))
        .collect();
    match pairs.is_empty() {
        true => String::new(),
        false => format!("{{{}}}", pairs.join(",")),
    }
}

pub fn header(out: &mut String, name: &str, help: &str, kind: &str) {
    let _ = writeln!(out, "# HELP {name} {help}\n# TYPE {name} {kind}");
}

pub fn counters(out: &mut String, family: &Family<Counter>) {
    header(out, family.name, family.help, "counter");
    for (values, counter) in family.all() {
        let labels = labels(family.labels, &values, None);
        let _ = writeln!(out, "{}{labels} {}", family.name, counter.get());
    }
}

pub fn histograms(out: &mut String, family: &Family<Histogram>) {
    header(out, family.name, family.help, "histogram");
    let name = family.name;
    for (values, histogram) in family.all() {
        let bounds = BUCKETS.iter().map(|bound| bound.to_string());
        for (bound, count) in bounds.zip(histogram.bucket_counts()) {
            let labels = labels(family.labels, &values, Some(("le", &bound)));
            let _ = writeln!(out, "{name}_bucket{labels} {count}");
        }
        let total = histogram.count();
        let all = labels(family.labels, &values, Some(("le", "+Inf")));
        let plain = labels(family.labels, &values, None);
        let _ = writeln!(out, "{name}_bucket{all} {total}");
        let _ = writeln!(out, "{name}_sum{plain} {}", histogram.sum_seconds());
        let _ = writeln!(out, "{name}_count{plain} {total}");
    }
}
