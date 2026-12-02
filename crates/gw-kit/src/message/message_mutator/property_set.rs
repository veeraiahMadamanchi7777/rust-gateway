//! Property sets: resource files of type `properties`, in the syntax of
//! Java properties files, read by `<AssignVariable><PropertySetRef>`.

use super::Resources;

/// The value of `key` in the property set `name`, from the bundle's or
/// the environment's `properties/{name}.properties`.
pub fn lookup(resources: &Resources, name: &str, key: &str) -> Option<String> {
    let bytes = resources.get(&format!("properties/{name}.properties"))?;
    let text = String::from_utf8_lossy(bytes);
    logical_lines(&text)
        .into_iter()
        .filter_map(|line| entry(&line))
        .rfind(|(k, _)| k == key)
        .map(|(_, v)| v)
}

/// Lines with comments and blank lines dropped and backslash
/// continuations joined.
fn logical_lines(text: &str) -> Vec<String> {
    let mut lines = Vec::new();
    let mut pending: Option<String> = None;
    for raw in text.lines() {
        let line = raw.trim_start();
        if pending.is_none() && (line.is_empty() || line.starts_with(['#', '!'])) {
            continue;
        }
        let mut joined = pending.take().unwrap_or_default();
        let continued = ends_with_odd_backslashes(line);
        joined.push_str(if continued {
            &line[..line.len() - 1]
        } else {
            line
        });
        if continued {
            pending = Some(joined);
        } else {
            lines.push(joined);
        }
    }
    lines.extend(pending);
    lines
}

fn ends_with_odd_backslashes(line: &str) -> bool {
    line.chars().rev().take_while(|c| *c == '\\').count() % 2 == 1
}

/// A `key=value`, `key: value` or `key value` line, unescaped.
fn entry(line: &str) -> Option<(String, String)> {
    let mut key = String::new();
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '\\' => key.push(unescape(chars.next()?, &mut chars)),
            '=' | ':' | ' ' | '\t' => break,
            c => key.push(c),
        }
    }
    let rest: String = chars.collect();
    let rest = rest.trim_start();
    let rest = rest.strip_prefix(['=', ':']).unwrap_or(rest).trim_start();
    let mut value = String::new();
    let mut chars = rest.chars().peekable();
    while let Some(c) = chars.next() {
        let c = if c == '\\' {
            unescape(chars.next()?, &mut chars)
        } else {
            c
        };
        value.push(c);
    }
    Some((key, value))
}

fn unescape(c: char, rest: &mut std::iter::Peekable<std::str::Chars<'_>>) -> char {
    match c {
        't' => '\t',
        'n' => '\n',
        'r' => '\r',
        'f' => '\u{c}',
        'u' => {
            let hex: String = (0..4).filter_map(|_| rest.next()).collect();
            u32::from_str_radix(&hex, 16)
                .ok()
                .and_then(char::from_u32)
                .unwrap_or('\u{fffd}')
        }
        other => other,
    }
}
