//! `application/x-www-form-urlencoded` bodies: used wherever a policy reads
//! or writes form parameters.

/// Decode a form body into name/value pairs, in order.
pub fn decode(body: &str) -> Vec<(String, String)> {
    body.split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
            (unescape(name), unescape(value))
        })
        .collect()
}

pub fn encode(pairs: &[(String, String)]) -> String {
    let parts: Vec<String> = pairs
        .iter()
        .map(|(n, v)| format!("{}={}", escape(n), escape(v)))
        .collect();
    parts.join("&")
}

fn unescape(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = (bytes[i] == b'%')
            .then(|| text.get(i + 1..i + 3))
            .flatten()
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        match (bytes[i], hex) {
            (_, Some(byte)) => {
                out.push(byte);
                i += 2;
            }
            (b'+', _) => out.push(b' '),
            (other, _) => out.push(other),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'*' => {
                out.push(byte as char)
            }
            b' ' => out.push('+'),
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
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
