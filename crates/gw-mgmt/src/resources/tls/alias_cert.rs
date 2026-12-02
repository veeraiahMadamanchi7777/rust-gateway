//! An alias's certificate: `getCertificate` (the PEM text), `csr` (a
//! PKCS #10 request for the alias's private key, PEM) and `update`
//! (a new certificate, PEM or DER, for the same key).

use crate::error::{ApiError, ApiResult};
use crate::paging::flag;
use crate::path::check_org;
use crate::records;
use crate::resources::alias_pem::{self, Checks};
use crate::resources::keystore_aliases::{find, OneAlias};
use crate::resources::keystores::record_key;
use crate::state::MgmtState;
use axum::extract::{Path, Query, Request, State};
use axum::http::header::CONTENT_TYPE;
use axum::response::{IntoResponse, Response};
use axum::Json;
use serde::Deserialize;
use serde_json::Value;

fn text(content_type: &'static str, body: String) -> Response {
    ([(CONTENT_TYPE, content_type)], body).into_response()
}

pub async fn certificate(
    State(s): State<MgmtState>,
    Path((o, e, k, a)): OneAlias,
) -> ApiResult<Response> {
    check_org(&s, &o)?;
    let (_, _, alias) = find(&s, &e, &k, &a).await?;
    Ok(text("application/x-pem-file", alias.cert_pem))
}

fn request_pem(cert_pem: &str, key_pem: &str) -> ApiResult<String> {
    let failed = |e: rcgen::Error| ApiError::invalid(format!("could not make the CSR: {e}"));
    let key = rcgen::KeyPair::from_pem(key_pem).map_err(failed)?;
    let from = rcgen::CertificateParams::from_ca_cert_pem(cert_pem).map_err(failed)?;
    // The subject and its names; the certificate's other extensions are
    // the CA's to choose.
    let mut params = rcgen::CertificateParams::default();
    params.distinguished_name = from.distinguished_name;
    params.subject_alt_names = from.subject_alt_names;
    let request = params.serialize_request(&key).map_err(failed)?;
    request.pem().map_err(failed)
}

pub async fn csr(State(s): State<MgmtState>, Path((o, e, k, a)): OneAlias) -> ApiResult<Response> {
    check_org(&s, &o)?;
    let (_, _, alias) = find(&s, &e, &k, &a).await?;
    let Some(key_pem) = alias.key_pem.as_deref() else {
        let message = format!("alias {a} holds no private key to make a CSR for");
        return Err(ApiError::invalid(message));
    };
    Ok(text(
        "application/pkcs10",
        request_pem(&alias.cert_pem, key_pem)?,
    ))
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct UpdateQuery {
    ignore_expiry_validation: Option<String>,
    ignore_newline_validation: Option<String>,
}

impl UpdateQuery {
    fn checks(&self, now: i64) -> ApiResult<Checks> {
        if self.ignore_expiry_validation.is_none() {
            let message = "the ignoreExpiryValidation query parameter is required";
            return Err(ApiError::invalid(message));
        }
        Ok(Checks {
            ignore_expiry: flag(&self.ignore_expiry_validation, "ignoreExpiryValidation")?,
            ignore_newline: flag(&self.ignore_newline_validation, "ignoreNewlineValidation")?,
            now,
        })
    }
}

/// The new certificate is the request body, or the `file` field of a
/// `multipart/form-data` body.
pub async fn update(
    State(s): State<MgmtState>,
    Path((o, e, k, a)): OneAlias,
    Query(query): Query<UpdateQuery>,
    request: Request,
) -> ApiResult<Json<Value>> {
    check_org(&s, &o)?;
    let now = s.now_millis() / 1000;
    let checks = query.checks(now)?;
    let (mut keystore, version, _) = find(&s, &e, &k, &a).await?;
    let bytes = crate::resources::import_body::zip_from(request).await?;
    let cert_pem = alias_pem::certificates(&bytes, checks)?;
    let alias = keystore.aliases.iter_mut().find(|x| x.alias == a);
    let alias = alias.ok_or_else(|| ApiError::not_found(format!("alias {a}")))?;
    alias.cert_pem = cert_pem;
    let shown = crate::resources::alias_info::shown(alias, now);
    let key = record_key(&s, &e, &k);
    records::update(s.entities.as_ref(), &key, &keystore, version).await?;
    Ok(Json(shown))
}
