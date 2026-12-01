//! The query and body of an alias upload. Only `format=keycertfile` is
//! taken: `keyFile` (left out for a truststore), `certFile` and
//! `password` in a `multipart/form-data` body. `pkcs12` and
//! `selfsignedcert` are refused by name.

use super::alias_pem::{self, Checks};
use crate::error::{ApiError, ApiResult};
use axum::extract::{FromRequest, Multipart, Request};
use gw_kit::entities::KeystoreAlias;
use serde::Deserialize;

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AliasQuery {
    pub alias: Option<String>,
    pub format: Option<String>,
    pub ignore_expiry_validation: Option<String>,
    pub ignore_newline_validation: Option<String>,
}

/// A query flag: `true` or `false`, absent is false.
pub fn flag(value: &Option<String>, name: &str) -> ApiResult<bool> {
    match value.as_deref().map(str::trim) {
        None | Some("false") => Ok(false),
        Some("true") => Ok(true),
        Some(other) => Err(ApiError::invalid(format!(
            "{name} must be true or false, not `{other}`"
        ))),
    }
}

impl AliasQuery {
    pub fn checks(&self) -> ApiResult<Checks> {
        Ok(Checks {
            ignore_expiry: flag(&self.ignore_expiry_validation, "ignoreExpiryValidation")?,
            ignore_newline: flag(&self.ignore_newline_validation, "ignoreNewlineValidation")?,
        })
    }

    /// The alias name, after the format is known to be `keycertfile`.
    pub fn alias_name(&self) -> ApiResult<String> {
        match self.format.as_deref() {
            None => return Err(ApiError::invalid("the format query parameter is required")),
            Some("keycertfile") => {}
            Some(other @ ("pkcs12" | "selfsignedcert")) => {
                return Err(ApiError::invalid(format!(
                    "format `{other}` is not supported: upload the key and certificate \
                     as PEM files with format=keycertfile"
                )))
            }
            Some(other) => {
                let message =
                    format!("format `{other}` is not one of selfsignedcert, keycertfile or pkcs12");
                return Err(ApiError::invalid(message));
            }
        }
        let name = self.alias.clone().unwrap_or_default();
        if !super::keystores::valid_name(&name) {
            let message =
                format!("the alias query parameter `{name}` must match [\\w\\s-.]{{1,255}}");
            return Err(ApiError::invalid(message));
        }
        Ok(name)
    }
}

#[derive(Default)]
struct Files {
    key: Option<Vec<u8>>,
    cert: Option<Vec<u8>>,
}

async fn files(request: Request) -> ApiResult<Files> {
    let bad = |e: String| ApiError::invalid(format!("could not read the form: {e}"));
    let mut form = Multipart::from_request(request, &())
        .await
        .map_err(|e| bad(format!("{e} (keycertfile takes multipart/form-data)")))?;
    let mut files = Files::default();
    while let Some(field) = form.next_field().await.map_err(|e| bad(e.to_string()))? {
        let name = field.name().unwrap_or_default().to_string();
        let bytes = field
            .bytes()
            .await
            .map_err(|e| bad(e.to_string()))?
            .to_vec();
        match name.as_str() {
            "keyFile" => files.key = Some(bytes),
            "certFile" => files.cert = Some(bytes),
            // Only an encrypted key needs it, and those are refused.
            "password" => {}
            other => return Err(ApiError::invalid(format!("unknown form field `{other}`"))),
        }
    }
    Ok(files)
}

/// The alias the upload describes, checked.
pub async fn read(name: String, request: Request, checks: Checks) -> ApiResult<KeystoreAlias> {
    let files = files(request).await?;
    let cert = files
        .cert
        .ok_or_else(|| ApiError::invalid("the form has no `certFile` field"))?;
    let key_pem = match files.key {
        Some(key) => Some(alias_pem::private_key(&key)?),
        None => None,
    };
    Ok(KeystoreAlias {
        alias: name,
        cert_pem: alias_pem::certificates(&cert, checks)?,
        key_pem,
    })
}
