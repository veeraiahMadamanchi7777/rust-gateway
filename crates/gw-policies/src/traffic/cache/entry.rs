use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use gw_core::Message;
use serde::{Deserialize, Serialize};

/// A response as it is kept in the cache.
#[derive(Serialize, Deserialize)]
struct CachedResponse {
    status: u16,
    reason: String,
    headers: Vec<(String, String)>,
    /// Base64, so any body survives the trip.
    body: String,
}

pub fn encode(response: &Message) -> Vec<u8> {
    let headers = response.headers.iter();
    let cached = CachedResponse {
        status: response.status,
        reason: response.reason.clone(),
        headers: headers
            .map(|(n, v)| (n.to_string(), v.to_string()))
            .collect(),
        body: STANDARD.encode(&response.body),
    };
    serde_json::to_vec(&cached).unwrap_or_default()
}

/// `None` when the bytes are not a cached response (an invalid entry).
pub fn decode(bytes: &[u8]) -> Option<Message> {
    let cached: CachedResponse = serde_json::from_slice(bytes).ok()?;
    let mut response = Message::response(cached.status);
    response.reason = cached.reason;
    for (name, value) in &cached.headers {
        response.headers.add(name, value);
    }
    response.body = STANDARD.decode(cached.body).ok()?;
    Some(response)
}
