//! `format=selfsignedcert`: a new private key, and a certificate for it
//! signed with it, made from Apigee's `CertificateGenerationSpec` (the
//! JSON body). The alias is named in the body or the `alias` query
//! parameter.

use crate::error::{ApiError, ApiResult};
use gw_domain::entities::KeystoreAlias;
use josekit::jwk::alg::rsa::RsaKeyPair;
use josekit::jwk::KeyPair as _;
use rcgen::{CertificateParams, DnType, KeyPair, SignatureAlgorithm};
use serde::Deserialize;
use serde_json::Value;
use time::{Duration, OffsetDateTime};

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Subject {
    common_name: Option<String>,
    country_code: Option<String>,
    state: Option<String>,
    locality: Option<String>,
    org: Option<String>,
    org_unit: Option<String>,
    email: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct AltNames {
    subject_alternative_name: Vec<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
struct Spec {
    alias: Option<String>,
    key_size: Option<Value>,
    sig_alg: Option<String>,
    subject: Subject,
    #[serde(rename = "subjectAlternativeDNSNames")]
    alt_names: AltNames,
    cert_validity_in_days: Option<Value>,
}

/// A number given as a JSON number or a string; `default` when absent.
fn number(value: &Option<Value>, field: &str, default: i64) -> ApiResult<i64> {
    let bad = || ApiError::invalid(format!("{field} must be a number"));
    match value {
        None | Some(Value::Null) => Ok(default),
        Some(Value::String(text)) => text.trim().parse().map_err(|_| bad()),
        Some(other) => other.as_i64().ok_or_else(bad),
    }
}

fn rsa(bits: i64, alg: &'static SignatureAlgorithm) -> ApiResult<KeyPair> {
    if !(2048..=8192).contains(&bits) {
        return Err(ApiError::invalid("keySize must be from 2048 to 8192"));
    }
    let failed = |e: String| ApiError::invalid(format!("could not make the key: {e}"));
    let made = RsaKeyPair::generate(bits as u32).map_err(|e| failed(e.to_string()))?;
    let pem = String::from_utf8_lossy(&made.to_pem_private_key()).into_owned();
    KeyPair::from_pem_and_sign_algo(&pem, alg).map_err(|e| failed(e.to_string()))
}

fn key_pair(spec: &Spec) -> ApiResult<KeyPair> {
    let bits = number(&spec.key_size, "keySize", 2048)?;
    let ec = |alg| KeyPair::generate_for(alg).map_err(|e| ApiError::invalid(e.to_string()));
    match spec.sig_alg.as_deref().unwrap_or("SHA256withRSA") {
        "SHA256withRSA" => rsa(bits, &rcgen::PKCS_RSA_SHA256),
        "SHA384withRSA" => rsa(bits, &rcgen::PKCS_RSA_SHA384),
        "SHA512withRSA" => rsa(bits, &rcgen::PKCS_RSA_SHA512),
        "SHA256withECDSA" => ec(&rcgen::PKCS_ECDSA_P256_SHA256),
        "SHA384withECDSA" => ec(&rcgen::PKCS_ECDSA_P384_SHA384),
        other => Err(ApiError::invalid(format!(
            "sigAlg `{other}` is not one of SHA256withRSA, SHA384withRSA, SHA512withRSA, \
             SHA256withECDSA or SHA384withECDSA"
        ))),
    }
}

fn params(spec: &Spec, now: i64) -> ApiResult<CertificateParams> {
    let names = spec.alt_names.subject_alternative_name.clone();
    let mut params = CertificateParams::new(names).map_err(|e| ApiError::invalid(e.to_string()))?;
    let s = &spec.subject;
    let parts = [
        (DnType::CommonName, &s.common_name),
        (DnType::CountryName, &s.country_code),
        (DnType::StateOrProvinceName, &s.state),
        (DnType::LocalityName, &s.locality),
        (DnType::OrganizationName, &s.org),
        (DnType::OrganizationalUnitName, &s.org_unit),
        (
            DnType::CustomDnType(vec![1, 2, 840, 113549, 1, 9, 1]),
            &s.email,
        ),
    ];
    for (kind, value) in parts {
        if let Some(value) = value {
            params.distinguished_name.push(kind, value.as_str());
        }
    }
    let days = number(&spec.cert_validity_in_days, "certValidityInDays", 365)?;
    if days < 1 {
        return Err(ApiError::invalid("certValidityInDays must be at least 1"));
    }
    params.not_before =
        OffsetDateTime::from_unix_timestamp(now).unwrap_or(OffsetDateTime::UNIX_EPOCH);
    params.not_after = params.not_before + Duration::days(days);
    Ok(params)
}

/// The alias named in the body or in the query, checked.
fn name(spec: &Spec, from_query: Option<String>) -> ApiResult<String> {
    let name = spec.alias.clone().or(from_query).unwrap_or_default();
    if !crate::resources::keystores::valid_name(&name) {
        let message = format!("the alias `{name}` must match [\\w\\s-.]{{1,255}}");
        return Err(ApiError::invalid(message));
    }
    Ok(name)
}

/// The alias the spec describes, with its new key and certificate.
/// `now` is in seconds since the Unix epoch: the certificate's notBefore.
pub fn make(body: &[u8], from_query: Option<String>, now: i64) -> ApiResult<KeystoreAlias> {
    let spec: Spec = serde_json::from_slice(body).map_err(|e| {
        ApiError::invalid(format!("the body is not a CertificateGenerationSpec: {e}"))
    })?;
    let alias = name(&spec, from_query)?;
    let key = key_pair(&spec)?;
    let cert = params(&spec, now)?.self_signed(&key);
    let cert =
        cert.map_err(|e| ApiError::invalid(format!("could not make the certificate: {e}")))?;
    Ok(KeystoreAlias {
        alias,
        cert_pem: cert.pem(),
        key_pem: Some(key.serialize_pem()),
    })
}
