use std::time::{SystemTime, UNIX_EPOCH};

/// Apigee's default: `yyyy-MM-dd'T'HH:mm:ss.SSSZ`.
pub const DEFAULT_FORMAT: &str = "yyyy-MM-dd'T'HH:mm:ss.SSSZ";

/// Format a time in UTC with a Java `SimpleDateFormat` pattern. The
/// letters y, M, d, H, m, s, S and Z and quoted literals are supported;
/// anything else is copied as it is.
pub fn format(time: SystemTime, pattern: &str) -> String {
    let since = time.duration_since(UNIX_EPOCH).unwrap_or_default();
    let (days, seconds) = (since.as_secs() / 86_400, since.as_secs() % 86_400);
    let (year, month, day) = civil(days as i64);
    let mut out = String::new();
    let mut chars = pattern.chars().peekable();
    let mut quoted = false;
    while let Some(c) = chars.next() {
        let mut run = 1;
        while !quoted && chars.next_if_eq(&c).is_some() {
            run += 1;
        }
        let field = match c {
            '\'' => {
                quoted = !quoted;
                continue;
            }
            _ if quoted => None,
            'y' if run == 2 => Some((year % 100, 2)),
            'y' => Some((year, run)),
            'M' => Some((month, run)),
            'd' => Some((day, run)),
            'H' => Some(((seconds / 3600) as i64, run)),
            'm' => Some(((seconds / 60 % 60) as i64, run)),
            's' => Some(((seconds % 60) as i64, run)),
            'S' => Some((since.subsec_millis() as i64, run)),
            'Z' => {
                out.push_str("+0000");
                continue;
            }
            _ => None,
        };
        match field {
            Some((value, width)) => out.push_str(&format!("{value:0width$}")),
            None => out.extend(std::iter::repeat_n(c, run)),
        }
    }
    out
}

/// Year, month and day for a count of days since 1970-01-01.
fn civil(days: i64) -> (i64, i64, i64) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let day_of_era = z.rem_euclid(146_097);
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let shifted_month = (5 * day_of_year + 2) / 153;
    let day = day_of_year - (153 * shifted_month + 2) / 5 + 1;
    let month = if shifted_month < 10 {
        shifted_month + 3
    } else {
        shifted_month - 9
    };
    let year = year_of_era + era * 400 + i64::from(month <= 2);
    (year, month, day)
}
