//! Signed or encrypted: `<Type>`, `<Algorithm>` and `<Algorithms>` of
//! GenerateJWT and VerifyJWT. Apigee: `<Algorithm>` makes a signed JWT,
//! `<Algorithms>` (`<Key>`, `<Content>`) an encrypted one; `<Type>` is
//! optional and must agree; both elements present is the runtime fault
//! `InvalidConfiguration`.

use super::keys::ALGORITHMS;
use gw_core::{ConfigError, PolicyDef};
use gw_kit::jwe::{CONTENT_ALGORITHMS, KEY_ALGORITHMS};
use gw_kit::ElementReader;

/// The key and content encryption algorithms of an encrypted JWT.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Encryption {
    pub key: String,
    /// Required by GenerateJWT; VerifyJWT accepts any when absent.
    pub content: Option<String>,
}

pub enum Mode {
    Signed(Vec<String>),
    Encrypted(Encryption),
    /// Both `<Algorithm>` and `<Algorithms>`: every run fails.
    Conflicting,
}

const INVALID: &str = "is not a supported algorithm (InvalidValueForElement)";

/// `<Algorithm>`: one name or a comma-separated list, all supported.
pub fn algorithms(reader: &ElementReader) -> Result<Vec<String>, ConfigError> {
    let text = reader.text("Algorithm");
    let text =
        text.ok_or_else(|| reader.error("Algorithm", "is required (MissingConfigurationElement)"))?;
    let names: Vec<String> = text.split(',').map(|a| a.trim().to_string()).collect();
    match names.iter().all(|name| ALGORITHMS.contains(&name.as_str())) {
        true => Ok(names),
        false => Err(reader.error("Algorithm", INVALID)),
    }
}

fn named(
    list: &[&str],
    reader: &ElementReader,
    child: &str,
) -> Result<Option<String>, ConfigError> {
    let Some(name) = reader.text(child).map(str::trim) else {
        return Ok(None);
    };
    match list.contains(&name) {
        true => Ok(Some(name.to_string())),
        false => Err(reader.error(child, &format!("{name} {INVALID}"))),
    }
}

/// `<Algorithms>`; `generating` makes `<Content>` required.
fn encryption(reader: &ElementReader, generating: bool) -> Result<Encryption, ConfigError> {
    let missing = |child: &str| reader.error(child, "is required (MissingConfigurationElement)");
    let key = named(&KEY_ALGORITHMS, reader, "Key")?.ok_or_else(|| missing("Key"))?;
    let content = named(&CONTENT_ALGORITHMS, reader, "Content")?;
    if generating && content.is_none() {
        return Err(missing("Content"));
    }
    Ok(Encryption { key, content })
}

impl Mode {
    pub fn read(def: &PolicyDef, generating: bool) -> Result<Mode, ConfigError> {
        let reader = ElementReader::new(&def.name, &def.config);
        let several = reader.child("Algorithms");
        let mode = match (reader.child("Algorithm"), &several) {
            (Some(_), Some(_)) => Mode::Conflicting,
            (None, Some(inner)) => Mode::Encrypted(encryption(inner, generating)?),
            _ => Mode::Signed(algorithms(&reader)?),
        };
        let declared = reader.text("Type").map(str::trim);
        let agrees = match (&mode, declared) {
            (_, None) | (Mode::Conflicting, _) => true,
            (Mode::Signed(_), Some(kind)) => kind == "Signed",
            (Mode::Encrypted(_), Some(kind)) => kind == "Encrypted",
        };
        match agrees {
            true => Ok(mode),
            false => Err(reader.error("Type", "does not match <Algorithm> or <Algorithms>")),
        }
    }
}
