//! Apigee's `Alias` for a stored alias: its name, its type (`KEY_CERT`
//! with a private key, `CERT` without) and `certsInfo`, one `CertInfo`
//! per certificate of the chain, read from the PEM.

use gw_domain::entities::KeystoreAlias;
use serde_json::{json, Value};
use std::time::{SystemTime, UNIX_EPOCH};
use x509_parser::certificate::X509Certificate;
use x509_parser::extensions::GeneralName;
use x509_parser::pem::Pem;

/// Java's names for the usual signature algorithms; the OID otherwise.
fn signature_name(oid: &str) -> String {
    let name = match oid {
        "1.2.840.113549.1.1.5" => "SHA1withRSA",
        "1.2.840.113549.1.1.11" => "SHA256withRSA",
        "1.2.840.113549.1.1.12" => "SHA384withRSA",
        "1.2.840.113549.1.1.13" => "SHA512withRSA",
        "1.2.840.10045.4.3.2" => "SHA256withECDSA",
        "1.2.840.10045.4.3.3" => "SHA384withECDSA",
        "1.2.840.10045.4.3.4" => "SHA512withECDSA",
        "1.3.101.112" => "Ed25519",
        other => other,
    };
    name.to_string()
}

fn key_algorithm(oid: &str) -> String {
    let name = match oid {
        "1.2.840.113549.1.1.1" => "RSA",
        "1.2.840.10045.2.1" => "EC",
        "1.3.101.112" => "Ed25519",
        other => other,
    };
    name.to_string()
}

fn alternative_names(cert: &X509Certificate) -> Vec<String> {
    let Ok(Some(found)) = cert.subject_alternative_name() else {
        return Vec::new();
    };
    let shown = |name: &GeneralName| match name {
        GeneralName::DNSName(dns) => dns.to_string(),
        GeneralName::RFC822Name(mail) => mail.to_string(),
        GeneralName::URI(uri) => uri.to_string(),
        GeneralName::IPAddress(ip) => ip_text(ip),
        other => other.to_string(),
    };
    found.value.general_names.iter().map(shown).collect()
}

fn ip_text(bytes: &[u8]) -> String {
    match bytes.len() {
        4 => std::net::Ipv4Addr::new(bytes[0], bytes[1], bytes[2], bytes[3]).to_string(),
        16 => {
            let array: [u8; 16] = bytes.try_into().unwrap_or_default();
            std::net::Ipv6Addr::from(array).to_string()
        }
        _ => format!("{bytes:?}"),
    }
}

fn validity(from: i64, until: i64) -> &'static str {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let now = now.as_secs() as i64;
    match (now < from, now > until) {
        (true, _) => "Not yet",
        (_, true) => "No",
        _ => "Yes",
    }
}

fn cert_info(cert: &X509Certificate) -> Value {
    let (from, until) = (cert.validity().not_before, cert.validity().not_after);
    let mut info = json!({
        "version": cert.version().0 + 1,
        "subject": cert.subject().to_string(),
        "issuer": cert.issuer().to_string(),
        "expiryDate": (until.timestamp() * 1000).to_string(),
        "validFrom": (from.timestamp() * 1000).to_string(),
        "isValid": validity(from.timestamp(), until.timestamp()),
        "subjectAlternativeNames": alternative_names(cert),
        "sigAlgName": signature_name(&cert.signature_algorithm.algorithm.to_id_string()),
        "publicKey": key_algorithm(&cert.public_key().algorithm.algorithm.to_id_string()),
        "serialNumber": cert.serial.to_string(),
    });
    if let Ok(Some(constraints)) = cert.basic_constraints() {
        info["basicConstraints"] = json!(format!("CA:{}", constraints.value.ca));
    }
    info
}

/// One `CertInfo` per certificate of the PEM text.
pub fn certs_info(pem: &str) -> Vec<Value> {
    let pems = Pem::iter_from_buffer(pem.as_bytes()).filter_map(Result::ok);
    let certs = pems.filter(|p| p.label == "CERTIFICATE");
    let parsed: Vec<Value> = certs
        .filter_map(|p| p.parse_x509().ok().map(|c| cert_info(&c)))
        .collect();
    parsed
}

pub fn shown(alias: &KeystoreAlias) -> Value {
    let kind = match alias.key_pem {
        Some(_) => "KEY_CERT",
        None => "CERT",
    };
    json!({
        "alias": alias.alias,
        "certsInfo": {"certInfo": certs_info(&alias.cert_pem)},
        "type": kind,
    })
}
