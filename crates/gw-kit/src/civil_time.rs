//! UTC calendar arithmetic for the few places configuration uses dates
//! (quota start times, cache expiry dates), without a date library.

use std::time::{Duration, SystemTime, UNIX_EPOCH};

const DAY: u64 = 86_400;

/// Days since 1970-01-01 of a proleptic Gregorian date.
pub fn days_from_civil(year: i64, month: u32, day: u32) -> i64 {
    let y = if month <= 2 { year - 1 } else { year };
    let era = y.div_euclid(400);
    let yoe = y.rem_euclid(400);
    let mp = (month as i64 + 9) % 12;
    let doy = (153 * mp + 2) / 5 + day as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The (year, month, day) of a day count since 1970-01-01.
pub fn civil_from_days(days: i64) -> (i64, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let month = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    let year = yoe + era * 400 + i64::from(month <= 2);
    (year, month, day)
}

/// A UTC date and time of day, or `None` when a field is out of range
/// or the date is before 1970.
pub fn utc(date: (i64, u32, u32), time: (u32, u32, u32)) -> Option<SystemTime> {
    let ((year, month, day), (hour, minute, second)) = (date, time);
    let valid = (1..=12).contains(&month) && (1..=31).contains(&day);
    if !valid || hour > 24 || minute > 59 || second > 59 {
        return None;
    }
    let days = u64::try_from(days_from_civil(year, month, day)).ok()?;
    let seconds = days * DAY + (hour * 3600 + minute * 60 + second) as u64;
    Some(UNIX_EPOCH + Duration::from_secs(seconds))
}

/// Whole days since 1970-01-01 at a point in time.
pub fn day_number(time: SystemTime) -> i64 {
    let seconds = time.duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs());
    (seconds / DAY) as i64
}

fn numbers<const N: usize>(text: &str, separator: char) -> Option<[i64; N]> {
    let parts: Vec<i64> = text
        .split(separator)
        .map(|p| p.trim().parse().ok())
        .collect::<Option<_>>()?;
    parts.try_into().ok()
}

/// `HH:mm:ss` as (hour, minute, second).
pub fn parse_time_of_day(text: &str) -> Option<(u32, u32, u32)> {
    let [h, m, s] = numbers::<3>(text.trim(), ':')?;
    let ok = (0..=24).contains(&h) && (0..60).contains(&m) && (0..60).contains(&s);
    ok.then_some((h as u32, m as u32, s as u32))
}

/// `yyyy-MM-dd HH:mm:ss` in UTC, the notation of Quota's `<StartTime>`.
pub fn parse_date_time(text: &str) -> Option<SystemTime> {
    let (date, time) = text.trim().split_once(' ')?;
    let [year, month, day] = numbers::<3>(date, '-')?;
    if year < 1000 {
        return None;
    }
    utc((year, month as u32, day as u32), parse_time_of_day(time)?)
}
