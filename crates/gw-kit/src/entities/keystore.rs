//! Keystores, truststores and references: the environment records that
//! `<SSLInfo>` names. All live in `Scope::Environment(env)`.
//!
//! | `EntityKind` | Record name       | Type          |
//! |--------------|-------------------|---------------|
//! | `Keystore`   | the keystore name | [`Keystore`]  |
//! | `Reference`  | the reference name| [`Reference`] |
//!
//! A keystore record holds its aliases whole, PEM as text:
//!
//! ```json
//! {"name": "payments-keystore",
//!  "aliases": [{"alias": "gateway-client",
//!               "certPem": "-----BEGIN CERTIFICATE-----\n...",
//!               "keyPem": "-----BEGIN PRIVATE KEY-----\n..."}]}
//! ```
//!
//! `certPem` is the certificate followed by its chain; `keyPem` is absent
//! for a certificate without a key. A truststore is a keystore: every
//! certificate of every alias is trusted. A reference is Apigee's
//! `Reference` resource (`name`, `description`, `resourceType`, `refers`).

use gw_core::ports::{EntityKind, EntityStore, Scope, StoreResult};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct KeystoreAlias {
    pub alias: String,
    pub cert_pem: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub key_pem: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Keystore {
    pub name: String,
    pub aliases: Vec<KeystoreAlias>,
}

impl Keystore {
    pub fn alias(&self, name: &str) -> Option<&KeystoreAlias> {
        self.aliases.iter().find(|a| a.alias == name)
    }

    /// Every certificate in the store, as one PEM text (a truststore).
    pub fn trusted_pem(&self) -> String {
        let certs: Vec<&str> = self.aliases.iter().map(|a| a.cert_pem.trim()).collect();
        certs.join("\n")
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Reference {
    pub name: String,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub description: String,
    /// `KeyStore` or `TrustStore`.
    pub resource_type: String,
    /// The keystore the reference stands for.
    pub refers: String,
}

/// The keystores and references of one environment.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct TlsStores {
    pub keystores: BTreeMap<String, Keystore>,
    pub references: BTreeMap<String, Reference>,
}

impl TlsStores {
    /// Records that do not decode are left out.
    pub async fn load(store: &dyn EntityStore, org: &str, env: &str) -> StoreResult<TlsStores> {
        let scope = Scope::Environment(env.to_string());
        let mut stores = TlsStores::default();
        for record in store.list(org, &scope, EntityKind::Keystore).await? {
            if let Ok(keystore) = serde_json::from_value::<Keystore>(record.body) {
                stores.keystores.insert(keystore.name.clone(), keystore);
            }
        }
        for record in store.list(org, &scope, EntityKind::Reference).await? {
            if let Ok(reference) = serde_json::from_value::<Reference>(record.body) {
                stores.references.insert(reference.name.clone(), reference);
            }
        }
        Ok(stores)
    }

    /// The keystore that `name` stands for: `ref://<reference>` or the
    /// keystore's own name.
    pub fn resolve(&self, name: &str) -> Result<&Keystore, String> {
        let direct = match name.trim().strip_prefix("ref://") {
            None => name.trim(),
            Some(reference) => match self.references.get(reference) {
                Some(found) => found.refers.as_str(),
                None => return Err(format!("reference `{reference}` does not exist")),
            },
        };
        let found = self.keystores.get(direct);
        found.ok_or_else(|| format!("keystore `{direct}` does not exist"))
    }
}
