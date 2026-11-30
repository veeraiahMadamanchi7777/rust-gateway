use gw_kit::civil_time::{civil_from_days, day_number, utc};
use gw_kit::{RateWindow, WindowKind};
use std::str::FromStr;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TimeUnit {
    Second,
    Minute,
    Hour,
    Day,
    Week,
    Month,
    Year,
}

impl FromStr for TimeUnit {
    type Err = ();

    fn from_str(text: &str) -> Result<Self, ()> {
        Ok(match text.trim().to_ascii_lowercase().as_str() {
            "second" => TimeUnit::Second,
            "minute" => TimeUnit::Minute,
            "hour" => TimeUnit::Hour,
            "day" => TimeUnit::Day,
            "week" => TimeUnit::Week,
            "month" => TimeUnit::Month,
            "year" => TimeUnit::Year,
            _ => return Err(()),
        })
    }
}

const DAY: u64 = 86_400;

impl TimeUnit {
    /// The length of `interval` units for windows that are not aligned to
    /// the calendar. A month is 28 days there, as Apigee documents.
    pub fn length(self, interval: u64) -> Duration {
        let seconds = match self {
            TimeUnit::Second => 1,
            TimeUnit::Minute => 60,
            TimeUnit::Hour => 3600,
            TimeUnit::Day => DAY,
            TimeUnit::Week => 7 * DAY,
            TimeUnit::Month => 28 * DAY,
            TimeUnit::Year => 365 * DAY,
        };
        Duration::from_secs(seconds * interval.max(1))
    }

    /// The window of a quota with no `type`: it begins at the start of the
    /// minute, hour, day, week (Monday) or month in UTC.
    pub fn aligned_window(self, interval: u64, now: SystemTime) -> RateWindow {
        let interval = interval.max(1);
        let months = match self {
            TimeUnit::Month => interval,
            TimeUnit::Year => interval * 12,
            // 1970-01-05 was a Monday.
            TimeUnit::Week => {
                return from(UNIX_EPOCH + Duration::from_secs(4 * DAY), self, interval)
            }
            _ => return from(UNIX_EPOCH, self, interval),
        };
        let (year, month, _) = civil_from_days(day_number(now));
        let index = year as u64 * 12 + (month as u64 - 1);
        let first = index - index % months;
        let month_start = |index: u64| {
            let date = ((index / 12) as i64, (index % 12) as u32 + 1, 1);
            utc(date, (0, 0, 0)).unwrap_or(UNIX_EPOCH)
        };
        let (start, end) = (month_start(first), month_start(first + months));
        let length = end.duration_since(start).unwrap_or_default();
        RateWindow::new(WindowKind::Calendar { start }, length)
    }
}

fn from(start: SystemTime, unit: TimeUnit, interval: u64) -> RateWindow {
    RateWindow::new(WindowKind::Calendar { start }, unit.length(interval))
}
