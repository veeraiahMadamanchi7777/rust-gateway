//! AWS Signature Version 4 in the `Authorization` header: the canonical
//! request, the string to sign, the signing key and the signature, for a
//! request that is about to be sent. Checked against AWS's own signing
//! test suite (`tests/sigv4_suite.rs`).
//!
//! The path is taken as it will be sent and URI-encoded once per
//! segment, as every service but S3 expects (S3 is not covered). The
//! query-string (presigned URL) form is not built.

mod canonical;
mod element;
mod encode;
mod key;
mod resolve;
mod time;

pub use element::{AwsSigV4, CredentialSource, Setting};
pub use key::sha256_hex;
pub use resolve::{process_environment, Environment, Resolved};
pub use time::amz_date;

use gw_core::Headers;
use std::fmt;
use std::time::SystemTime;

/// An access key. `Debug` never shows the secret or the token.
#[derive(Clone, PartialEq, Eq)]
pub struct Credentials {
    pub access_key_id: String,
    pub secret_access_key: String,
    pub session_token: Option<String>,
}

impl fmt::Debug for Credentials {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Credentials")
            .field("access_key_id", &self.access_key_id)
            .finish_non_exhaustive()
    }
}

/// Which headers the signature covers.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SignedHeaders {
    /// Every header of the request.
    All,
    /// `host`, `content-type` and every `x-amz-*` header: AWS's minimum
    /// plus what services check, leaving out what a client may change.
    Minimum,
}

#[derive(Debug, Clone, Copy)]
pub struct Options {
    /// Remove `.` and `..` segments and empty segments from the path.
    pub normalize_path: bool,
    /// Send the body's hash as `X-Amz-Content-Sha256` (and sign it).
    pub content_sha256_header: bool,
    pub signed_headers: SignedHeaders,
}

impl Options {
    /// What the gateway uses for every service it signs for.
    pub const GATEWAY: Options = Options {
        normalize_path: true,
        content_sha256_header: true,
        signed_headers: SignedHeaders::Minimum,
    };
}

/// Who signs, for which region and service.
pub struct Signer<'a> {
    pub credentials: &'a Credentials,
    pub region: &'a str,
    pub service: &'a str,
    pub options: Options,
}

/// The request as it will be sent. `url` is absolute or starts at the
/// path; the headers gain `Host` (when absent), `X-Amz-Date`, the token,
/// the body hash and `Authorization`.
pub struct Request<'a> {
    pub method: &'a str,
    pub url: &'a str,
    pub headers: &'a mut Headers,
    pub body: &'a [u8],
}

/// The intermediate texts, for tests and for diagnosing a refusal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Signed {
    pub canonical_request: String,
    pub string_to_sign: String,
    pub signature: String,
}

impl Signer<'_> {
    /// Sign `request` at `now`, adding the headers to it.
    pub fn sign(&self, request: Request<'_>, now: SystemTime) -> Signed {
        let (stamp, date) = amz_date(now);
        let target = encode::Target::parse(request.url);
        let headers = request.headers;
        if let (None, Some(host)) = (headers.get("host"), target.host_header()) {
            headers.set("Host", &host);
        }
        headers.remove("authorization");
        headers.set("X-Amz-Date", &stamp);
        if let Some(token) = &self.credentials.session_token {
            headers.set("X-Amz-Security-Token", token);
        }
        let payload = sha256_hex(request.body);
        if self.options.content_sha256_header {
            headers.set("X-Amz-Content-Sha256", &payload);
        }
        let canonical = canonical::Canonical::build(request.method, &target, headers, self.options);
        let canonical_request = canonical.text(&payload);
        let scope = format!("{date}/{}/{}/aws4_request", self.region, self.service);
        let string_to_sign = format!(
            "AWS4-HMAC-SHA256\n{stamp}\n{scope}\n{}",
            sha256_hex(canonical_request.as_bytes())
        );
        let key = key::signing_key(&self.credentials.secret_access_key, &date, self);
        let signature = key::hex(&key::hmac(&key, string_to_sign.as_bytes()));
        let authorization = format!(
            "AWS4-HMAC-SHA256 Credential={}/{scope}, SignedHeaders={}, Signature={signature}",
            self.credentials.access_key_id, canonical.signed
        );
        headers.set("Authorization", &authorization);
        Signed {
            canonical_request,
            string_to_sign,
            signature,
        }
    }
}
