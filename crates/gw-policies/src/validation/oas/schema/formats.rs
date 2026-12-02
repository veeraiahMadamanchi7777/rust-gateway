//! The `format` values Apigee's page lists as supported: boolean, date,
//! date-time, double, email, float, int32/int64, ipv4/ipv6, md5,
//! sha1/sha256/sha512, string, uri, uri-template, uuid. Other formats
//! (binary, byte, password among them) are not checked. A format applies
//! to the type it describes: a string format to strings, a numeric one to
//! numbers.

use serde_json::Value;
use std::net::{Ipv4Addr, Ipv6Addr};

pub fn conforms(format: &str, value: &Value) -> bool {
    match value {
        Value::String(text) => string(format, text),
        Value::Number(_) => number(format, value),
        _ => true,
    }
}

fn number(format: &str, value: &Value) -> bool {
    let whole = value.as_i64();
    match format {
        "int32" => whole.is_some_and(|n| i32::try_from(n).is_ok()),
        "int64" => {
            whole.is_some()
                || value
                    .as_f64()
                    .is_some_and(|f| f.fract() == 0.0 && f.abs() < 9.2e18)
        }
        _ => true,
    }
}

fn string(format: &str, text: &str) -> bool {
    match format {
        "date" => date(text),
        "date-time" => date_time(text),
        "email" => email(text),
        "ipv4" => text.parse::<Ipv4Addr>().is_ok(),
        "ipv6" => text.parse::<Ipv6Addr>().is_ok(),
        "uuid" => uuid(text),
        "uri" => uri(text),
        "uri-template" => uri_template(text),
        "md5" => hex(text, 32),
        "sha1" => hex(text, 40),
        "sha256" => hex(text, 64),
        "sha512" => hex(text, 128),
        _ => true,
    }
}

fn digits(text: &str) -> Option<u32> {
    let all = !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    all.then(|| text.parse().ok()).flatten()
}

/// `full-date` of RFC 3339: `2024-02-29`.
fn date(text: &str) -> bool {
    let parts: Vec<&str> = text.split('-').collect();
    let [y, m, d] = parts.as_slice() else {
        return false;
    };
    let (Some(year), Some(month), Some(day)) = (digits(y), digits(m), digits(d)) else {
        return false;
    };
    let leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
    let days = match month {
        2 if leap => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        1..=12 => 31,
        _ => return false,
    };
    y.len() == 4 && m.len() == 2 && d.len() == 2 && (1..=days).contains(&day)
}

/// `date-time` of RFC 3339: `2024-02-29T10:30:00Z`, `...00.5+02:00`.
fn date_time(text: &str) -> bool {
    let Some((day, time)) = text.split_once(['T', 't']) else {
        return false;
    };
    let (clock, offset) = match time.find(['Z', 'z', '+', '-']) {
        Some(at) => time.split_at(at),
        None => return false,
    };
    let clock = clock.split_once('.').map_or(clock, |(whole, fraction)| {
        if digits(fraction).is_some() {
            whole
        } else {
            ""
        }
    });
    let offset_ok = matches!(offset, "Z" | "z") || hh_mm(&offset[1..], 23, 59);
    date(day) && hh_mm_ss(clock) && offset_ok
}

fn hh_mm(text: &str, hours: u32, minutes: u32) -> bool {
    let Some((h, m)) = text.split_once(':') else {
        return false;
    };
    let fits = |part: &str, max: u32| part.len() == 2 && digits(part).is_some_and(|n| n <= max);
    fits(h, hours) && fits(m, minutes)
}

fn hh_mm_ss(text: &str) -> bool {
    let Some((hm, s)) = text.rsplit_once(':') else {
        return false;
    };
    hh_mm(hm, 23, 59) && s.len() == 2 && digits(s).is_some_and(|n| n <= 60)
}

fn email(text: &str) -> bool {
    let Some((local, domain)) = text.rsplit_once('@') else {
        return false;
    };
    let clean = |part: &str| !part.is_empty() && !part.contains(char::is_whitespace);
    clean(local) && clean(domain) && !domain.starts_with('.') && !domain.ends_with('.')
}

fn uuid(text: &str) -> bool {
    let groups: Vec<&str> = text.split('-').collect();
    let lengths: Vec<usize> = groups.iter().map(|g| g.len()).collect();
    lengths == [8, 4, 4, 4, 12]
        && groups
            .iter()
            .all(|g| g.bytes().all(|b| b.is_ascii_hexdigit()))
}

fn uri(text: &str) -> bool {
    let Some((scheme, _)) = text.split_once(':') else {
        return false;
    };
    let mut chars = scheme.chars();
    let starts = chars.next().is_some_and(|c| c.is_ascii_alphabetic());
    let rest = chars.all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c));
    starts && rest && !text.contains(char::is_whitespace)
}

fn uri_template(text: &str) -> bool {
    let mut open = false;
    for c in text.chars() {
        match c {
            '{' if open => return false,
            '{' => open = true,
            '}' if !open => return false,
            '}' => open = false,
            c if c.is_whitespace() => return false,
            _ => {}
        }
    }
    !open
}

fn hex(text: &str, length: usize) -> bool {
    text.len() == length && text.bytes().all(|b| b.is_ascii_hexdigit())
}
