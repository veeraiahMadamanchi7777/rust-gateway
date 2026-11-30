//! The lifetime a response's own headers allow (`UseResponseCacheHeaders`):
//! `Cache-Control: s-maxage`, else `max-age`, else `Expires`.

use gw_core::Message;
use gw_kit::parse_http_date;
use std::time::{Duration, SystemTime};

fn directive(control: &str, name: &str) -> Option<u64> {
    let values = control
        .split(',')
        .filter_map(|d| d.trim().strip_prefix(name));
    values.filter_map(|v| v.trim().parse().ok()).next()
}

pub fn header_ttl(response: &Message, now: SystemTime) -> Option<Duration> {
    let control = response.headers.get("Cache-Control");
    let control = control.unwrap_or_default().to_ascii_lowercase();
    let seconds = directive(&control, "s-maxage=").or_else(|| directive(&control, "max-age="));
    if let Some(seconds) = seconds {
        return Some(Duration::from_secs(seconds));
    }
    let expires = parse_http_date(response.headers.get("Expires")?)?;
    // A date already past means the response is stale at once.
    Some(expires.duration_since(now).unwrap_or_default())
}
