//! JWT access tokens (RFC 9068): signing one for an issued token and
//! checking one that a request presents. They are not stored.

use super::faults::{self, denied, refuse, Refusal};
use super::jwt_config::JwtConfig;
use gw_core::{MessageContext, Variables};
use gw_domain::entities::AccessToken;
use gw_kit::{DecodedJwt, JwtCodec, JwtError, JwtKey};
use serde_json::{json, Map, Value};

const TYPE: &str = "at+JWT";
const MANDATORY: [&str; 6] = ["iss", "sub", "jti", "exp", "iat", "client_id"];

/// The minimum secret length Apigee enforces, in bytes.
fn minimum_secret(algorithm: &str) -> usize {
    match algorithm {
        "HS256" => 32,
        "HS384" => 48,
        _ => 64,
    }
}

enum KeyUse {
    Sign,
    Verify,
}

fn key(vars: &dyn Variables, jwt: &JwtConfig, used: KeyUse) -> Result<JwtKey, Refusal> {
    let unresolved = || refuse(faults::JWT_SIGNING_FAILED, "the key variable is not set");
    let text = jwt.key.resolve(vars).ok_or_else(unresolved)?;
    if jwt.hmac() {
        if text.len() < minimum_secret(&jwt.algorithm) {
            return Err(refuse(faults::INSUFFICIENT_KEY_LENGTH, &jwt.algorithm));
        }
        return Ok(JwtKey::Secret(text.into_bytes()));
    }
    Ok(match used {
        KeyUse::Sign => JwtKey::PrivatePem(text),
        KeyUse::Verify => JwtKey::PublicPem(text),
    })
}

/// `(http|https)://{domain}/{basepath}` of the proxy that issues the token.
fn issuer(ctx: &MessageContext) -> String {
    let text = |name: &str| ctx.get(name).map(|v| v.to_string()).unwrap_or_default();
    let scheme = Some(text("client.scheme")).filter(|s| !s.is_empty());
    let scheme = scheme.unwrap_or_else(|| "https".into());
    let host = text("request.header.host");
    format!("{scheme}://{host}{}", text("proxy.basepath"))
}

/// The signed JWT for a token about to be issued.
pub fn sign(ctx: &MessageContext, jwt: &JwtConfig, token: &AccessToken) -> Result<String, Refusal> {
    let key = key(ctx, jwt, KeyUse::Sign)?;
    let subject = Some(token.end_user.as_str()).filter(|u| !u.is_empty());
    let mut header = Map::new();
    header.insert("alg".into(), json!(jwt.algorithm));
    header.insert("typ".into(), json!(TYPE));
    let claims = json!({
        "iss": issuer(ctx),
        "sub": subject.unwrap_or(&token.client_id),
        "jti": uuid::Uuid::new_v4().to_string(),
        "exp": token.expires_at / 1000,
        "iat": token.issued_at / 1000,
        "client_id": token.client_id,
        "scope": token.scope,
    });
    let claims = claims.as_object().cloned().unwrap_or_default();
    let failed = |e: JwtError| refuse(faults::JWT_SIGNING_FAILED, format!("{e:?}"));
    JwtCodec::sign(&header, &claims, &key).map_err(failed)
}

fn check_header(decoded: &DecodedJwt, jwt: &JwtConfig) -> Result<(), Refusal> {
    let algorithm = decoded.algorithm();
    let known = algorithm.starts_with("HS") || algorithm.starts_with("RS");
    if !known {
        return Err(refuse(faults::INVALID_JWT_ALGORITHM, algorithm));
    }
    if algorithm != jwt.algorithm {
        return Err(refuse(faults::JWT_ALGORITHM_MISMATCH, algorithm));
    }
    let kind = decoded.header.get("typ").and_then(Value::as_str);
    match kind.is_some_and(|t| t.eq_ignore_ascii_case(TYPE)) {
        true => Ok(()),
        false => Err(denied(faults::INVALID_JWT_TYPE)),
    }
}

/// The token a valid JWT stands for, as far as its claims say.
fn token_of(token: &str, claims: &Map<String, Value>) -> AccessToken {
    let text = |name: &str| claims.get(name).and_then(Value::as_str).unwrap_or("");
    let seconds = |name: &str| claims.get(name).and_then(Value::as_i64).unwrap_or(0);
    let user = Some(text("sub")).filter(|s| *s != text("client_id"));
    AccessToken {
        access_token: token.to_string(),
        token_type: "Bearer".into(),
        status: "approved".into(),
        client_id: text("client_id").to_string(),
        issued_at: seconds("iat") * 1000,
        expires_at: seconds("exp") * 1000,
        scope: text("scope").to_string(),
        end_user: user.unwrap_or("").to_string(),
        ..Default::default()
    }
}

/// Check a presented JWT access token: format, header, signature and
/// mandatory claims. Expiry is left to the caller, which has the clock.
pub fn verify(vars: &dyn Variables, jwt: &JwtConfig, token: &str) -> Result<AccessToken, Refusal> {
    let undecodable = |e: JwtError| refuse(faults::JWT_DECODING_FAILED, format!("{e:?}"));
    let decoded = JwtCodec::decode(token).map_err(undecodable)?;
    check_header(&decoded, jwt)?;
    let key = key(vars, jwt, KeyUse::Verify)?;
    JwtCodec::verify(&decoded, &key).map_err(|_| denied(faults::INVALID_JWT_SIGNATURE))?;
    let absent = MANDATORY.iter().find(|c| !decoded.claims.contains_key(**c));
    if let Some(claim) = absent {
        return Err(refuse(faults::MISSING_JWT_CLAIMS, claim));
    }
    Ok(token_of(token, &decoded.claims))
}
