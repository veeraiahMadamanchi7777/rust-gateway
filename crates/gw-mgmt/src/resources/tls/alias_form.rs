//! The query and body of an alias upload. `format=keycertfile` takes
//! `keyFile` (left out for a truststore), `certFile` and `password` in a
//! `multipart/form-data` body; `pkcs12` takes `file` and `password`
//! (`alias_pkcs12.rs`); `selfsignedcert` is in `alias_self_signed.rs`.

use crate::error::{ApiError, ApiResult};
use crate::paging::flag;
use crate::resources::alias_pem::{self, Checks};
use axum::extract::{FromRequest, Multipart, Request};
use gw_domain::entities::KeystoreAlias;
use serde::Deserialize;

/// The `format` query parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    KeyCertFile,
    Pkcs12,
    SelfSigned,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct AliasQuery {
    pub alias: Option<String>,
    pub format: Option<String>,
    pub ignore_expiry_validation: Option<String>,
    pub ignore_newline_validation: Option<String>,
    #[serde(rename = "_password")]
    pub password: Option<String>,
}

impl AliasQuery {
    /// The checks, with `now` in seconds since the Unix epoch.
    pub fn checks(&self, now: i64) -> ApiResult<Checks> {
        Ok(Checks {
            ignore_expiry: flag(&self.ignore_expiry_validation, "ignoreExpiryValidation")?,
            ignore_newline: flag(&self.ignore_newline_validation, "ignoreNewlineValidation")?,
            now,
        })
    }

    pub fn format(&self) -> ApiResult<Format> {
        match self.format.as_deref() {
            None => Err(ApiError::invalid("the format query parameter is required")),
            Some("keycertfile") => Ok(Format::KeyCertFile),
            Some("selfsignedcert") => Ok(Format::SelfSigned),
            Some("pkcs12") => Ok(Format::Pkcs12),
            Some(other) => {
                let message =
                    format!("format `{other}` is not one of selfsignedcert, keycertfile or pkcs12");
                Err(ApiError::invalid(message))
            }
        }
    }

    /// The alias name of a `keycertfile` or `pkcs12` upload: the query
    /// must give it.
    pub fn alias_name(&self) -> ApiResult<String> {
        let name = self.alias.clone().unwrap_or_default();
        if !crate::resources::keystores::valid_name(&name) {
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
    file: Option<Vec<u8>>,
    password: Option<Vec<u8>>,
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
            "file" => files.file = Some(bytes),
            "password" => files.password = Some(bytes),
            other => return Err(ApiError::invalid(format!("unknown form field `{other}`"))),
        }
    }
    Ok(files)
}

/// The alias a `keycertfile` or `pkcs12` upload describes, checked.
pub async fn read(
    name: String,
    request: Request,
    query: &AliasQuery,
    now: i64,
) -> ApiResult<KeystoreAlias> {
    let (format, checks) = (query.format()?, query.checks(now)?);
    let files = files(request).await?;
    // The deprecated `_password` query parameter; the form's field wins.
    let password = query.password.as_deref().map(str::as_bytes);
    let password = files.password.as_deref().or(password);
    if format == Format::Pkcs12 {
        let file = files.file.as_deref();
        let file = file.ok_or_else(|| ApiError::invalid("the form has no `file` field"))?;
        return crate::resources::alias_pkcs12::alias(name, file, password, checks);
    }
    let cert = files
        .cert
        .ok_or_else(|| ApiError::invalid("the form has no `certFile` field"))?;
    let key_pem = match files.key {
        Some(key) => Some(alias_pem::private_key(&key, password)?),
        None => None,
    };
    Ok(KeystoreAlias {
        alias: name,
        cert_pem: alias_pem::certificates(&cert, checks)?,
        key_pem,
    })
}
