//! The few `java.util.TimeZone` IDs the gateway understands, without a
//! time zone database: UTC and GMT, fixed offsets (`GMT+05:30`), and the
//! United States zones with their current daylight saving rule (since
//! 2007: second Sunday of March to first Sunday of November).

use crate::civil_time::{civil_from_days, days_from_civil};

const HOUR: i32 = 3600;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimeZone {
    /// Standard-time offset from UTC in seconds.
    offset: i32,
    /// The abbreviations in standard and daylight time, when the zone has
    /// daylight saving time.
    daylight: Option<(&'static str, &'static str)>,
    name: String,
}

/// `(ids, standard offset in hours, standard and daylight abbreviations)`.
type Zone = (
    &'static [&'static str],
    i32,
    Option<(&'static str, &'static str)>,
);

const ZONES: &[Zone] = &[
    (&["UTC", "GMT", "Z", "UCT", "Etc/UTC", "Etc/GMT"], 0, None),
    (
        &["PST", "America/Los_Angeles", "US/Pacific", "PST8PDT"],
        -8,
        Some(("PST", "PDT")),
    ),
    (
        &["America/Denver", "US/Mountain", "MST7MDT"],
        -7,
        Some(("MST", "MDT")),
    ),
    (&["MST", "America/Phoenix", "US/Arizona"], -7, None),
    (
        &["CST", "America/Chicago", "US/Central", "CST6CDT"],
        -6,
        Some(("CST", "CDT")),
    ),
    (
        &["America/New_York", "US/Eastern", "EST5EDT"],
        -5,
        Some(("EST", "EDT")),
    ),
    (&["EST"], -5, None),
    (&["HST", "Pacific/Honolulu", "US/Hawaii"], -10, None),
];

/// `+hh`, `+hhmm`, `+hh:mm` or `+h`, as it follows `GMT` or `UTC`.
fn fixed(text: &str) -> Option<i32> {
    let sign = match text.chars().next()? {
        '+' => 1,
        '-' => -1,
        _ => return None,
    };
    let digits: String = text[1..].chars().filter(|c| *c != ':').collect();
    if digits.is_empty() || digits.len() > 4 || !digits.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let (hours, minutes) = match digits.len() {
        1 | 2 => (digits.as_str(), "0"),
        length => digits.split_at(length - 2),
    };
    let (hours, minutes): (i32, i32) = (hours.parse().ok()?, minutes.parse().ok()?);
    (hours < 24 && minutes < 60).then_some(sign * (hours * HOUR + minutes * 60))
}

/// Days since 1970 of the `nth` Sunday (1-based) of a month.
fn nth_sunday(year: i64, month: u32, nth: i64) -> i64 {
    let first = days_from_civil(year, month, 1);
    // 1970-01-01 was a Thursday; 0 = Sunday.
    let weekday = (first + 4).rem_euclid(7);
    first + (7 - weekday) % 7 + 7 * (nth - 1)
}

impl TimeZone {
    pub fn utc() -> Self {
        TimeZone {
            offset: 0,
            daylight: None,
            name: "UTC".to_string(),
        }
    }

    /// The zone for a Java time zone ID, or `None` when the ID is not one
    /// of those listed in this file.
    pub fn parse(id: &str) -> Option<Self> {
        let id = id.trim();
        let known = ZONES.iter().find(|(ids, ..)| ids.contains(&id));
        if let Some((ids, hours, daylight)) = known {
            return Some(TimeZone {
                offset: hours * HOUR,
                daylight: *daylight,
                name: daylight
                    .map_or(ids[0], |(standard, _)| standard)
                    .to_string(),
            });
        }
        let rest = id.strip_prefix("GMT").or_else(|| id.strip_prefix("UTC"))?;
        let offset = fixed(rest)?;
        let (sign, abs) = (if offset < 0 { '-' } else { '+' }, offset.abs());
        Some(TimeZone {
            offset,
            daylight: None,
            name: format!("GMT{sign}{:02}:{:02}", abs / HOUR, abs % HOUR / 60),
        })
    }

    fn in_daylight_time(&self, epoch_seconds: i64) -> bool {
        if self.daylight.is_none() {
            return false;
        }
        let standard = epoch_seconds + i64::from(self.offset);
        let (year, ..) = civil_from_days(standard.div_euclid(86_400));
        // Both changes happen at 02:00 local time: 02:00 standard in
        // March, 01:00 standard (02:00 daylight) in November.
        let start = nth_sunday(year, 3, 2) * 86_400 + 2 * 3600;
        let end = nth_sunday(year, 11, 1) * 86_400 + 3600;
        (start..end).contains(&standard)
    }

    /// Seconds east of UTC at a point in time.
    pub fn offset_at(&self, epoch_seconds: i64) -> i32 {
        self.offset + i32::from(self.in_daylight_time(epoch_seconds)) * HOUR
    }

    /// `UTC`, `PST` or `PDT`, `GMT+05:30`.
    pub fn abbreviation(&self, epoch_seconds: i64) -> &str {
        match self.daylight {
            Some((_, daylight)) if self.in_daylight_time(epoch_seconds) => daylight,
            _ => &self.name,
        }
    }
}
