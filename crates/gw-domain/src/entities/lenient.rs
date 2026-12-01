//! Apigee's management API writes some numbers as JSON strings
//! (`"issuedAt": "1700000000000"`); its tooling writes them bare too.

use serde::{Deserialize, Deserializer};

#[derive(Deserialize)]
#[serde(untagged)]
enum Number {
    Int(i64),
    Float(f64),
    Text(String),
}

/// An `i64` given as a number or a string; anything else reads as zero.
pub fn int<'de, D: Deserializer<'de>>(deserializer: D) -> Result<i64, D::Error> {
    let value = Option::<Number>::deserialize(deserializer)?;
    Ok(match value {
        Some(Number::Int(n)) => n,
        Some(Number::Float(f)) => f as i64,
        Some(Number::Text(text)) => text.trim().parse().unwrap_or_default(),
        None => 0,
    })
}
