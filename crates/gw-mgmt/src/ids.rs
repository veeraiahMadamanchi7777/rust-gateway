//! Generated identifiers: app and developer ids, consumer keys and secrets.

use rand::distributions::Alphanumeric;
use rand::Rng;

pub fn uuid() -> String {
    uuid::Uuid::new_v4().to_string()
}

/// Random letters and digits, as Apigee generates keys and secrets.
pub fn random(length: usize) -> String {
    let rng = rand::thread_rng();
    rng.sample_iter(&Alphanumeric)
        .take(length)
        .map(char::from)
        .collect()
}

pub fn now_millis() -> i64 {
    gw_control::records::now_millis()
        .parse()
        .unwrap_or_default()
}
