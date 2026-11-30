use super::{arg, TemplateFn};
use regex::Regex;

pub const FUNCTIONS: &[(&str, TemplateFn)] = &[
    ("toUpperCase", |a| arg(a, 0).to_uppercase()),
    ("toLowerCase", |a| arg(a, 0).to_lowercase()),
    ("substring", substring),
    ("replaceAll", |a| replace(a, true)),
    ("replaceFirst", |a| replace(a, false)),
];

/// `substring(str,start[,end])`. Negative indexes count from the end.
fn substring(a: &[String]) -> String {
    let chars: Vec<char> = arg(a, 0).chars().collect();
    let len = chars.len() as i64;
    let index = |text: &str, default: i64| -> usize {
        let n = text.parse::<i64>().unwrap_or(default);
        (if n < 0 { len + n } else { n }).clamp(0, len) as usize
    };
    let start = index(arg(a, 1), 0);
    let end = if a.len() > 2 {
        index(arg(a, 2), len)
    } else {
        chars.len()
    };
    if start >= end {
        return String::new();
    }
    chars[start..end].iter().collect()
}

/// `replaceAll(string,regex,value)` and `replaceFirst(string,regex,value)`.
/// An invalid regex leaves the string unchanged.
fn replace(a: &[String], all: bool) -> String {
    match Regex::new(arg(a, 1)) {
        Ok(re) if all => re.replace_all(arg(a, 0), arg(a, 2)).into_owned(),
        Ok(re) => re.replace(arg(a, 0), arg(a, 2)).into_owned(),
        Err(_) => arg(a, 0).to_string(),
    }
}
