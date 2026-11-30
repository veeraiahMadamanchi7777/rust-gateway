/// Percent-encodes `raw` so it can be one segment of a file path or of a
/// store key. Letters, digits and `_ - @ .` are kept, so ordinary names
/// read as written; every other byte, and a leading dot, becomes `%XX`.
/// The result never contains a separator and is never `.` or `..`, and
/// two different inputs never give the same output.
pub(crate) fn escape(raw: &str) -> String {
    let mut out = String::with_capacity(raw.len());
    for (index, byte) in raw.bytes().enumerate() {
        let plain = byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b'@');
        if plain || (byte == b'.' && index > 0) {
            out.push(byte as char);
        } else {
            out.push_str(&format!("%{byte:02X}"));
        }
    }
    out
}
