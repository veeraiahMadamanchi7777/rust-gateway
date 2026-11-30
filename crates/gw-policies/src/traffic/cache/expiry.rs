use gw_core::{ConfigError, Variables};
use gw_kit::civil_time::{civil_from_days, day_number, parse_time_of_day, utc};
use gw_kit::{ElementReader, RefOrValue};
use std::time::{Duration, SystemTime};

const DAY: Duration = Duration::from_secs(86_400);
/// The longest an entry may live, applied when a date is in the past.
const MAX_TTL: Duration = Duration::from_secs(30 * 86_400);

/// `<ExpirySettings>`: when a cache entry expires. When several children
/// are given, the first of timeout, date and time of day wins.
#[derive(Debug, Clone)]
pub struct ExpirySettings {
    timeout: Option<RefOrValue<u64>>,
    date: Option<RefOrValue<String>>,
    time_of_day: Option<RefOrValue<String>>,
}

impl ExpirySettings {
    pub fn read(policy: &ElementReader) -> Result<ExpirySettings, ConfigError> {
        let settings = policy
            .child("ExpirySettings")
            .ok_or_else(|| policy.error("ExpirySettings", "is required"))?;
        let timeout = match RefOrValue::read(&settings, "TimeoutInSeconds")? {
            Some(timeout) => Some(timeout),
            None => RefOrValue::read(&settings, "TimeoutInSec")?,
        };
        let expiry = ExpirySettings {
            timeout,
            date: RefOrValue::read(&settings, "ExpiryDate")?,
            time_of_day: RefOrValue::read(&settings, "TimeOfDay")?,
        };
        let any = expiry.timeout.is_some() || expiry.date.is_some() || expiry.time_of_day.is_some();
        match any {
            true => Ok(expiry),
            false => {
                Err(policy.error("ExpirySettings", "needs a timeout, a date or a time of day"))
            }
        }
    }

    /// How long an entry stored at `now` lives.
    pub fn ttl(&self, vars: &dyn Variables, now: SystemTime) -> Duration {
        if let Some(seconds) = self.timeout.as_ref().and_then(|t| t.resolve(vars)) {
            return Duration::from_secs(seconds);
        }
        let until = |at: Option<SystemTime>| at.and_then(|at| at.duration_since(now).ok());
        if let Some(date) = self.date.as_ref().and_then(|d| d.resolve(vars)) {
            return until(parse_date(&date))
                .filter(|d| !d.is_zero())
                .unwrap_or(MAX_TTL);
        }
        let time = self.time_of_day.as_ref().and_then(|t| t.resolve(vars));
        let today = civil_from_days(day_number(now));
        match time
            .and_then(|t| parse_time_of_day(&t))
            .and_then(|t| utc(today, t))
        {
            // A time already past today means that time tomorrow.
            Some(at) => until(Some(at))
                .filter(|d| !d.is_zero())
                .or(until(Some(at + DAY)))
                .unwrap_or(DAY),
            None => MAX_TTL,
        }
    }
}

/// `mm-dd-yyyy`, at midnight UTC.
fn parse_date(text: &str) -> Option<SystemTime> {
    let parts: Vec<i64> = text
        .trim()
        .split('-')
        .map(|p| p.parse().ok())
        .collect::<Option<_>>()?;
    let [month, day, year] = parts[..] else {
        return None;
    };
    utc((year, month as u32, day as u32), (0, 0, 0))
}
