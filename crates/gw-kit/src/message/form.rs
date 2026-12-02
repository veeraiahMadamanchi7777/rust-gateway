//! `application/x-www-form-urlencoded` bodies: used wherever a policy reads
//! or writes form parameters.

/// Decode a form body into name/value pairs, in order.
pub fn decode(body: &str) -> Vec<(String, String)> {
    gw_core::url_code::decode_pairs(body)
}

pub fn encode(pairs: &[(String, String)]) -> String {
    gw_core::url_code::encode_pairs(pairs)
}

/// The form parameters in a message body.
pub fn read(message: &gw_core::Message) -> Vec<(String, String)> {
    decode(&message.content())
}

/// Replace the body with form parameters and mark it as a form.
pub fn write(message: &mut gw_core::Message, pairs: &[(String, String)]) {
    message.body = encode(pairs).into_bytes();
    message
        .headers
        .set("Content-Type", "application/x-www-form-urlencoded");
}

/// Whether the message carries a form: its Content-Type is
/// `application/x-www-form-urlencoded`.
pub fn is_form(message: &gw_core::Message) -> bool {
    let content_type = message.headers.get("Content-Type").unwrap_or_default();
    content_type
        .to_ascii_lowercase()
        .starts_with("application/x-www-form-urlencoded")
}
