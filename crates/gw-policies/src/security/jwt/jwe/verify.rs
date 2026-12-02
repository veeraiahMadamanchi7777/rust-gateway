//! VerifyJWT for an encrypted JWT: the header's `alg` and `enc` against
//! `<Algorithms>`, then decryption. The claims are checked afterwards as
//! for a signed JWT.

use super::super::faults::{self, refuse, Refusal};
use super::super::mode::Encryption;
use super::faults::refusal;
use super::keys::JweKeyConfig;
use gw_core::MessageContext;
use gw_kit::{jwe, DecodedJwt};
use serde_json::Value;

/// The header field `name` as text.
fn field<'a>(header: &'a serde_json::Map<String, Value>, name: &str) -> &'a str {
    header.get(name).and_then(Value::as_str).unwrap_or_default()
}

pub async fn decrypt(
    ctx: &MessageContext,
    token: &str,
    expected: &Encryption,
    keys: &JweKeyConfig,
) -> Result<DecodedJwt, Refusal> {
    if !jwe::is_encrypted(token) {
        return Err(refuse(faults::FAILED_TO_DECODE, "not an encrypted JWT"));
    }
    let header = jwe::header(token).map_err(|e| refusal(e, keys))?;
    let algorithm = field(&header, "alg");
    if algorithm.is_empty() {
        return Err(refuse(faults::NO_ALGORITHM_IN_HEADER, ""));
    }
    if algorithm != expected.key {
        return Err(refuse(faults::ALGORITHM_MISMATCH, algorithm));
    }
    let content = field(&header, "enc");
    if expected
        .content
        .as_deref()
        .is_some_and(|wanted| wanted != content)
    {
        return Err(refuse(faults::ALGORITHM_MISMATCH, content));
    }
    let (key, _) = keys.resolve(ctx).await?;
    jwe::decrypt(token, algorithm, &key).map_err(|e| refusal(e, keys))
}
