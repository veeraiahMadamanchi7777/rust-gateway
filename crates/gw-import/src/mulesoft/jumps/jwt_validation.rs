//! MuleSoft `jwt-validation` to VerifyJWT: the token from the bearer
//! header or the header `jwtExpression` names, the algorithm from
//! `signingMethod` and `signingKeyLength`, the key from a JWKS URL or the
//! text `textKey`, and the claim checks VerifyJWT has (`jwt_claims`). An
//! HMAC key is a secret: it goes to a key value map, read by a
//! KeyValueMapOperations policy, never into the bundle. With
//! `skipClientIdValidation` false, the token's client id is checked as an
//! API key. A call without a token is answered 400, as MuleSoft
//! documents (VerifyJWT's own fault is 401).

use super::super::expr;
use super::{answer, jwt_claims};
use crate::prelude::*;

/// MuleSoft's documented default of `jwtExpression`.
const TOKEN_HEADER: &str = "#[attributes.headers['jwt']]";

enum Key {
    Jwks(String),
    /// The flow variable the PEM is assigned to.
    Public(String),
    /// The flow variable the secret is read into.
    Secret(String),
}

fn algorithm(cfg: &mut Fields) -> Result<String, Skip> {
    let method = cfg.string("signingMethod").unwrap_or("rsa".into());
    let length = cfg.int("signingKeyLength").unwrap_or(256);
    let family = match method.as_str() {
        "rsa" => "RS",
        "hmac" => "HS",
        "es" => "ES",
        other => return Err(Skip::because(format!("the signing method `{other}` is not translated"))),
    };
    match length {
        256 | 384 | 512 => Ok(format!("{family}{length}")),
        other => Err(Skip::because(format!("a key length of {other} is not translated"))),
    }
}

/// A short, stable name for a secret, so the same secret is stored once.
pub(super) fn fingerprint(text: &str) -> String {
    let hash = text.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| {
        (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3)
    });
    format!("{:08x}", hash >> 32)
}

/// Store the secret in a key value map and read it before VerifyJWT.
fn secret(text: String, out: &mut Out) -> Key {
    let map = format!("mulesoft-jwt-{}", fingerprint(&text));
    let variable = format!("private.{map}");
    out.config(Record::Kvm(map.clone(), vec![("key".into(), text)]));
    out.policy(Stage::Auth, "KeyValueMapOperations", |p| {
        p.attr("mapIdentifier", &map);
        p.child("Scope").text("environment");
        let get = p.child("Get").attr("assignTo", &variable);
        get.path("Key/Parameter").text("key");
    });
    Key::Secret(variable)
}

/// A public key given as text: VerifyJWT reads it from a variable, which
/// an AssignMessage sets before it.
fn public(text: &str, out: &mut Out) -> Key {
    let variable = format!("mulesoft.jwt.key-{}", fingerprint(text));
    out.policy(Stage::Auth, "AssignMessage", |p| {
        let assign = p.child("AssignVariable");
        assign.child("Name").text(&variable);
        assign.child("Value").text(pem(text));
    });
    Key::Public(variable)
}

/// MuleSoft takes the PEM public key without its header and footer
/// lines; VerifyJWT reads it with them.
fn pem(text: &str) -> String {
    if text.contains("-----BEGIN") {
        return text.to_string();
    }
    let body: String = text.chars().filter(|c| !c.is_whitespace()).collect();
    let lines: Vec<String> = body.as_bytes().chunks(64).map(|c| String::from_utf8_lossy(c).into_owned()).collect();
    format!("-----BEGIN PUBLIC KEY-----\n{}\n-----END PUBLIC KEY-----", lines.join("\n"))
}

fn key(cfg: &mut Fields, algorithm: &str, out: &mut Out) -> Result<Key, Skip> {
    cfg.defaults(&[("jwksServiceTimeToLive", "60"), ("jwksServiceConnectionTimeout", "10000")]);
    let origin = cfg.string("jwtKeyOrigin").unwrap_or("text".into());
    let hmac = algorithm.starts_with("HS");
    match (origin.as_str(), hmac) {
        ("jwks", false) => {
            cfg.covered(&["textKey"]);
            let urls = cfg.string("jwksUrl").ok_or(Skip::because("it has no `jwksUrl`"))?;
            let mut each = urls.split(',').map(str::trim).filter(|u| !u.is_empty());
            let first = each.next().ok_or(Skip::because("`jwksUrl` names no URL"))?.to_string();
            if each.next().is_some() {
                out.approximated(format!("only the first JWKS URL, `{first}`, is read: VerifyJWT reads one"));
            }
            Ok(Key::Jwks(first))
        }
        ("text", _) => {
            cfg.covered(&["jwksUrl", "jwksServiceTimeToLive", "jwksServiceConnectionTimeout"]);
            let text = cfg.string("textKey").ok_or(Skip::because("it has no `textKey`"))?;
            Ok(if hmac { secret(text, out) } else { public(&text, out) })
        }
        (other, _) => Err(Skip::because(format!("the key origin `{other}` is not translated for {algorithm}"))),
    }
}

/// The variable the token is read from; `None` for the bearer header.
fn source(cfg: &mut Fields) -> Result<Option<String>, Skip> {
    let origin = cfg.string("jwtOrigin").unwrap_or("httpBearerAuthenticationHeader".into());
    if origin == "httpBearerAuthenticationHeader" {
        cfg.covered(&["jwtExpression"]);
        return Ok(None);
    }
    let expression = cfg.string("jwtExpression").unwrap_or(TOKEN_HEADER.into());
    let reason = format!("the jwtExpression `{expression}` is not translated");
    expr::variable(&expression).map(Some).ok_or(Skip::because(reason))
}

/// The claim `clientIdExpression` reads (`#[vars.claimSet.client_id]`).
fn client_claim(cfg: &mut Fields) -> Result<Option<String>, Skip> {
    if cfg.bool("skipClientIdValidation").unwrap_or(true) {
        cfg.covered(&["clientIdExpression"]);
        return Ok(None);
    }
    let expression = cfg.string("clientIdExpression").unwrap_or("#[vars.claimSet.client_id]".into());
    let inner = expression.trim().strip_prefix("#[vars.claimSet.").and_then(|e| e.strip_suffix(']'));
    let fine = inner.filter(|c| c.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'));
    let reason = format!("the clientIdExpression `{expression}` is not translated");
    fine.map(|c| Some(c.to_string())).ok_or(Skip::because(reason))
}

pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    let source = source(cfg)?;
    let algorithm = algorithm(cfg)?;
    let checks = jwt_claims::read(cfg, out)?;
    let client = client_claim(cfg)?;
    let key = key(cfg, &algorithm, out)?;
    let name = out.policy(Stage::Auth, "VerifyJWT", |p| {
        p.child("Algorithm").text(&algorithm);
        if let Some(source) = source {
            p.child("Source").text(source);
        }
        match key {
            Key::Jwks(url) => p.path("PublicKey/JWKS").attr("uri", url),
            Key::Public(variable) => p.path("PublicKey/Value").attr("ref", variable),
            Key::Secret(variable) => p.path("SecretKey/Value").attr("ref", variable),
        };
        jwt_claims::write(&checks, p);
    })
    .name()
    .to_string();
    let missing = "JWT.failed = true and fault.name = \"FailedToResolveVariable\"";
    answer::status(out, missing.into(), 400, "Bad Request");
    if let Some(claim) = client {
        out.approximated(format!(
            "the client id (claim `{claim}`) is checked as the key of an app; MuleSoft checks it against the API's contracts"
        ));
        let key = format!("jwt.{name}.decoded.claim.{claim}");
        out.policy(Stage::Auth, "VerifyAPIKey", |p| {
            p.child("APIKey").attr("ref", key);
        });
    }
    Ok(())
}
