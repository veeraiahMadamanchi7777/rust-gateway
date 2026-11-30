//! Message template functions, looked up by name through one registry.
//! Each family lives in its own file and exports a `FUNCTIONS` table, so a
//! new function is one entry in one table.

mod encode;
mod hash;
mod random;
mod string;

/// A template function: evaluated arguments in, text out.
pub type TemplateFn = fn(&[String]) -> String;

const TABLES: &[&[(&str, TemplateFn)]] = &[
    string::FUNCTIONS,
    hash::FUNCTIONS,
    encode::FUNCTIONS,
    random::FUNCTIONS,
];

/// Find a template function by its name.
pub fn lookup(name: &str) -> Option<TemplateFn> {
    TABLES
        .iter()
        .flat_map(|table| table.iter())
        .find(|(n, _)| *n == name)
        .map(|(_, f)| *f)
}

/// Argument `i` as text, or an empty string when it is missing.
fn arg(args: &[String], i: usize) -> &str {
    args.get(i).map(String::as_str).unwrap_or("")
}
