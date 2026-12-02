//! `compression.algorithm`: the request goes to the target compressed
//! with gzip or deflate, or uncompressed, whatever it came with.

use flate2::read::{GzDecoder, ZlibDecoder};
use flate2::write::{GzEncoder, ZlibEncoder};
use gw_core::Message;
use std::io::{Read, Write};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Compression {
    Gzip,
    Deflate,
    None,
}

impl Compression {
    pub fn parse(text: Option<&str>) -> Result<Option<Compression>, String> {
        match text.map(|t| t.trim().to_ascii_lowercase()).as_deref() {
            None => Ok(None),
            Some("gzip") => Ok(Some(Compression::Gzip)),
            Some("deflate") => Ok(Some(Compression::Deflate)),
            Some("none") => Ok(Some(Compression::None)),
            Some(other) => Err(format!(
                "compression.algorithm must be gzip, deflate or none, not `{other}`"
            )),
        }
    }

    /// Re-encode the body of `message`; one that cannot be decoded is
    /// left as it came.
    pub fn apply(self, message: &mut Message) {
        if message.body.is_empty() {
            return;
        }
        let encoding = message.headers.get("content-encoding").map(str::to_string);
        let Some(plain) = decoded(encoding.as_deref(), &message.body) else {
            return;
        };
        let (body, name) = match self {
            Compression::Gzip => (encode(GzEncoder::new(Vec::new(), level()), &plain), "gzip"),
            Compression::Deflate => (
                encode(ZlibEncoder::new(Vec::new(), level()), &plain),
                "deflate",
            ),
            Compression::None => (plain, ""),
        };
        message.body = body;
        match name.is_empty() {
            true => {
                message.headers.remove("content-encoding");
            }
            false => message.headers.set("Content-Encoding", name),
        }
        message.headers.remove("content-length");
    }
}

fn level() -> flate2::Compression {
    flate2::Compression::default()
}

fn decoded(encoding: Option<&str>, body: &[u8]) -> Option<Vec<u8>> {
    let mut plain = Vec::new();
    let read = match encoding.map(|e| e.trim().to_ascii_lowercase()).as_deref() {
        None | Some("") | Some("identity") => return Some(body.to_vec()),
        Some("gzip") => GzDecoder::new(body).read_to_end(&mut plain),
        Some("deflate") => ZlibDecoder::new(body).read_to_end(&mut plain),
        Some(_) => return None,
    };
    read.ok().map(|_| plain)
}

fn encode<W: Write + Finish>(mut encoder: W, plain: &[u8]) -> Vec<u8> {
    let _ = encoder.write_all(plain);
    encoder.done()
}

trait Finish {
    fn done(self) -> Vec<u8>;
}

impl Finish for GzEncoder<Vec<u8>> {
    fn done(self) -> Vec<u8> {
        self.finish().unwrap_or_default()
    }
}

impl Finish for ZlibEncoder<Vec<u8>> {
    fn done(self) -> Vec<u8> {
        self.finish().unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sent(compression: Compression, body: &[u8], encoding: Option<&str>) -> Message {
        let mut message = Message::request("POST", "/");
        message.body = body.to_vec();
        if let Some(encoding) = encoding {
            message.headers.set("Content-Encoding", encoding);
        }
        compression.apply(&mut message);
        message
    }

    #[test]
    fn gzip_then_none_gives_the_body_back() {
        let zipped = sent(Compression::Gzip, b"hello", None);
        assert_eq!(zipped.headers.get("content-encoding"), Some("gzip"));
        let plain = sent(Compression::None, &zipped.body, Some("gzip"));
        assert_eq!(plain.body, b"hello");
        assert_eq!(plain.headers.get("content-encoding"), None);
    }

    #[test]
    fn deflate_reencodes_a_gzip_body() {
        let zipped = sent(Compression::Gzip, b"hello", None);
        let deflated = sent(Compression::Deflate, &zipped.body, Some("gzip"));
        let plain = sent(Compression::None, &deflated.body, Some("deflate"));
        assert_eq!(plain.body, b"hello");
    }

    #[test]
    fn an_unknown_value_is_refused() {
        assert!(Compression::parse(Some("brotli")).is_err());
    }
}
