//! Configuration of the JWT access token operations: `<Algorithm>` and
//! the key elements, with the deployment errors the page lists.

use gw_core::ConfigError;
use gw_kit::{ElementReader, RefOrValue};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JwtUse {
    Sign,
    Verify,
}

pub struct JwtConfig {
    /// One of HS256, HS384, HS512, RS256, RS384, RS512.
    pub algorithm: String,
    /// The secret (HS*), the private key (RS*, signing) or the public
    /// key (RS*, verifying).
    pub key: RefOrValue<String>,
}

impl JwtConfig {
    pub fn hmac(&self) -> bool {
        self.algorithm.starts_with("HS")
    }
}

const ALGORITHMS: [&str; 6] = ["HS256", "HS384", "HS512", "RS256", "RS384", "RS512"];

fn refuse(reader: &ElementReader, child: &str, error: &str, why: &str) -> ConfigError {
    reader.error(child, &format!("{error}: {why}"))
}

/// The `<Value>` of a key element. Secrets and private keys come from a
/// `private.` variable; a public key may also be written inline.
fn key(
    reader: &ElementReader,
    child: &str,
    secret: bool,
) -> Result<RefOrValue<String>, ConfigError> {
    let holder = reader.child(child);
    let holder = holder.ok_or_else(|| {
        let why = format!("<{child}> is required for the algorithm");
        refuse(reader, child, "MissingKeyConfiguration", &why)
    })?;
    let value = holder.child("Value").ok_or_else(|| {
        refuse(
            reader,
            child,
            "EmptyValueElementForKeyConfiguration",
            "<Value> is required",
        )
    })?;
    let reference = value.attr("ref").unwrap_or("");
    let literal = value.element().text.trim();
    if reference.is_empty() && (secret || literal.is_empty()) {
        let why = "the ref attribute of <Value> is empty";
        return Err(refuse(
            reader,
            child,
            "EmptyRefAttributeForKeyconfiguration",
            why,
        ));
    }
    if secret && !reference.starts_with("private.") {
        let why = "the variable name needs the `private.` prefix";
        return Err(refuse(reader, child, "InvalidVariableNameForKey", why));
    }
    let literal = Some(literal.to_string()).filter(|l| !l.is_empty());
    Ok(RefOrValue::new(Some(reference), literal))
}

pub fn read(
    reader: &ElementReader,
    used: Option<JwtUse>,
) -> Result<Option<JwtConfig>, ConfigError> {
    let Some(used) = used else {
        return Ok(None);
    };
    let algorithm = reader.text("Algorithm").unwrap_or("").trim().to_string();
    if !ALGORITHMS.contains(&algorithm.as_str()) {
        let why = "expected one of HS256, HS384, HS512, RS256, RS384, RS512";
        return Err(refuse(reader, "Algorithm", "InvalidValueForAlgorithm", why));
    }
    let hmac = algorithm.starts_with("HS");
    let (wanted, secret) = match (hmac, used) {
        (true, _) => ("SecretKey", true),
        (false, JwtUse::Sign) => ("PrivateKey", true),
        (false, JwtUse::Verify) => ("PublicKey", false),
    };
    let misplaced = if hmac { "PrivateKey" } else { "SecretKey" };
    if reader.child(misplaced).is_some() {
        let why = format!("<{misplaced}> does not fit {algorithm}");
        return Err(refuse(reader, misplaced, "InvalidKeyConfiguration", &why));
    }
    let key = key(reader, wanted, secret)?;
    Ok(Some(JwtConfig { algorithm, key }))
}
