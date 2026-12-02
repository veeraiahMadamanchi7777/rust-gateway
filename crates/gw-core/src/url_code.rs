//! `application/x-www-form-urlencoded` coding, used for form bodies and
//! for query strings: the runtime decodes query parameters once, and
//! `Message::uri` encodes them again.

/// Decode a form or query string into name/value pairs, in order.
pub fn decode_pairs(text: &str) -> Vec<(String, String)> {
    text.split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let (name, value) = pair.split_once('=').unwrap_or((pair, ""));
            (decode(name), decode(value))
        })
        .collect()
}

/// Encode name/value pairs as a form or query string.
pub fn encode_pairs(pairs: &[(String, String)]) -> String {
    let parts: Vec<String> = pairs
        .iter()
        .map(|(n, v)| format!("{}={}", encode(n), encode(v)))
        .collect();
    parts.join("&")
}

/// Decode `%XX` escapes and `+` (a space); a malformed escape is kept.
pub fn decode(text: &str) -> String {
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

/// Encode a decoded query parameter name or value for a request line:
/// characters a query may carry stay as they are; a space is `%20`, and
/// `&`, `=`, `+`, `#` and `%` are escaped.
pub fn encode_query(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for byte in text.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' => out.push(byte as char),
            b'-' | b'.' | b'_' | b'~' | b'!' | b'$' | b'\'' | b'(' | b')' | b'*' | b',' | b';'
            | b':' | b'@' | b'/' | b'?' => out.push(byte as char),
            other => out.push_str(&format!("%{other:02X}")),
        }
    }
    out
}

/// A query string from decoded pairs; a pair with an empty value is the
/// name alone.
pub fn query_string<'a>(pairs: impl Iterator<Item = &'a (String, String)>) -> String {
    let pair = |(n, v): &(String, String)| match v.is_empty() {
        true => encode_query(n),
        false => format!("{}={}", encode_query(n), encode_query(v)),
    };
    pairs.map(pair).collect::<Vec<_>>().join("&")
}

/// Encode everything but letters, digits and `-_.*`; a space is `+`.
pub fn encode(text: &str) -> String {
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
