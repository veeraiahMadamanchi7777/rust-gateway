//! Java `SimpleDateFormat` patterns, which Apigee uses for MessageLogging's
//! `<DateFormat>` and the JavaScript `crypto.dateFormat()`. Supported
//! letters: G y Y M L d D E u a H k K h m s S z Z X, and quoted text.
//! Names are English; week years follow the US rule (weeks start on
//! Sunday, week 1 holds 1 January).

use crate::civil_time::{civil_from_days, days_from_civil};
use crate::time_zone::TimeZone;

const MONTHS: [&str; 12] = [
    "January",
    "February",
    "March",
    "April",
    "May",
    "June",
    "July",
    "August",
    "September",
    "October",
    "November",
    "December",
];
const DAYS: [&str; 7] = [
    "Sunday",
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
];
const LETTERS: &str = "GyYMLdDEuaHkKhmsSzZX";

#[derive(Debug, Clone, PartialEq, Eq)]
enum Part {
    Literal(String),
    Field(char, usize),
}

/// A parsed pattern, ready to format any number of times.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JavaDateFormat {
    parts: Vec<Part>,
}

/// The fields of one moment in one time zone.
struct Moment {
    year: i64,
    month: u32,
    day: u32,
    days: i64,
    second_of_day: i64,
    millis: i64,
    offset: i32,
    zone: String,
}

impl Moment {
    fn new(epoch_millis: i64, zone: &TimeZone) -> Self {
        let epoch_seconds = epoch_millis.div_euclid(1000);
        let offset = zone.offset_at(epoch_seconds);
        let local = epoch_seconds + i64::from(offset);
        let days = local.div_euclid(86_400);
        let (year, month, day) = civil_from_days(days);
        Moment {
            year,
            month,
            day,
            days,
            second_of_day: local.rem_euclid(86_400),
            millis: epoch_millis.rem_euclid(1000),
            offset,
            zone: zone.abbreviation(epoch_seconds).to_string(),
        }
    }

    /// 0 = Sunday.
    fn weekday(&self) -> usize {
        (self.days + 4).rem_euclid(7) as usize
    }

    /// The year of the week this day is in (`Y`).
    fn week_year(&self) -> i64 {
        let next = days_from_civil(self.year + 1, 1, 1);
        let first_week_start = next - (next + 4).rem_euclid(7);
        self.year + i64::from(self.days >= first_week_start)
    }

    /// `+0000` (`Z`), or the ISO forms of `X`: `+00`, `+0000`, `+00:00`,
    /// with `Z` for UTC.
    fn offset_text(&self, iso_width: Option<usize>) -> String {
        let (sign, abs) = (if self.offset < 0 { '-' } else { '+' }, self.offset.abs());
        let (hours, minutes) = (abs / 3600, abs % 3600 / 60);
        match iso_width {
            Some(_) if self.offset == 0 => "Z".to_string(),
            Some(1) => format!("{sign}{hours:02}"),
            Some(3) => format!("{sign}{hours:02}:{minutes:02}"),
            _ => format!("{sign}{hours:02}{minutes:02}"),
        }
    }

    fn name(names: &[&str], index: usize, width: usize) -> String {
        match width {
            0..=3 => names[index][..3].to_string(),
            _ => names[index].to_string(),
        }
    }

    fn number(&self, letter: char) -> i64 {
        let hour = self.second_of_day / 3600;
        match letter {
            'y' => self.year,
            'Y' => self.week_year(),
            'M' | 'L' => i64::from(self.month),
            'd' => i64::from(self.day),
            'D' => self.days - days_from_civil(self.year, 1, 1) + 1,
            'u' => (self.weekday() as i64 + 6) % 7 + 1,
            'H' => hour,
            'k' => (hour + 23) % 24 + 1,
            'K' => hour % 12,
            'h' => (hour + 11) % 12 + 1,
            'm' => self.second_of_day / 60 % 60,
            's' => self.second_of_day % 60,
            _ => self.millis,
        }
    }

    fn field(&self, letter: char, width: usize) -> String {
        match letter {
            'G' => "AD".to_string(),
            'y' | 'Y' if width == 2 => format!("{:02}", self.number(letter) % 100),
            'M' | 'L' if width >= 3 => Self::name(&MONTHS, self.month as usize - 1, width),
            'E' => Self::name(&DAYS, self.weekday(), width),
            'a' => if self.second_of_day < 43_200 {
                "AM"
            } else {
                "PM"
            }
            .to_string(),
            'z' => self.zone.clone(),
            'Z' => self.offset_text(None),
            'X' => self.offset_text(Some(width)),
            _ => format!("{:0width$}", self.number(letter)),
        }
    }
}

impl JavaDateFormat {
    /// Parse a pattern. A letter that is not supported is an error that
    /// names it, as every letter is reserved in a Java pattern.
    pub fn parse(pattern: &str) -> Result<Self, String> {
        let mut parts = Vec::new();
        let mut chars = pattern.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '\'' {
                let mut text = String::new();
                while let Some(quoted) = chars.next() {
                    match (quoted, chars.peek()) {
                        ('\'', Some('\'')) => text.push(chars.next().unwrap_or('\'')),
                        ('\'', _) => break,
                        _ => text.push(quoted),
                    }
                }
                // Two quotes with nothing between them are one quote.
                parts.push(Part::Literal(if text.is_empty() {
                    "'".into()
                } else {
                    text
                }));
            } else if c.is_ascii_alphabetic() {
                if !LETTERS.contains(c) {
                    return Err(format!("the pattern letter `{c}` is not supported"));
                }
                let mut width = 1;
                while chars.next_if_eq(&c).is_some() {
                    width += 1;
                }
                parts.push(Part::Field(c, width));
            } else {
                parts.push(Part::Literal(c.to_string()));
            }
        }
        Ok(JavaDateFormat { parts })
    }

    /// Format a time given in milliseconds since the Unix epoch.
    pub fn format(&self, epoch_millis: i64, zone: &TimeZone) -> String {
        let moment = Moment::new(epoch_millis, zone);
        let text = |part: &Part| match part {
            Part::Literal(text) => text.clone(),
            Part::Field(letter, width) => moment.field(*letter, *width),
        };
        self.parts.iter().map(text).collect()
    }
}
