//! HTTP dates as response headers carry them (`Expires`).

use crate::civil_time::{parse_time_of_day, utc};
use std::time::SystemTime;

const MONTHS: [&str; 12] = [
    "jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec",
];

/// `Thu, 08 Jul 2021 10:01:40 GMT` (RFC 9110's preferred form). `None`
/// for anything else, including the obsolete forms.
pub fn parse_http_date(text: &str) -> Option<SystemTime> {
    let (_weekday, rest) = text.trim().split_once(", ")?;
    let mut parts = rest.split_ascii_whitespace();
    let day: u32 = parts.next()?.parse().ok()?;
    let name = parts.next()?.to_ascii_lowercase();
    let month = MONTHS.iter().position(|m| *m == name)? as u32 + 1;
    let year: i64 = parts.next()?.parse().ok()?;
    let time = parse_time_of_day(parts.next()?)?;
    match parts.next() {
        Some("GMT") | Some("UTC") => utc((year, month, day), time),
        _ => None,
    }
}
