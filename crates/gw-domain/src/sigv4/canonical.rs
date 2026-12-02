//! The canonical request: method, URI, query, headers, the signed header
//! names and the payload hash, one per line.

use super::encode::{canonical_path, canonical_query, Target};
use super::{Options, SignedHeaders};
use gw_core::Headers;
use std::collections::BTreeMap;

pub struct Canonical {
    head: String,
    headers: String,
    /// The signed header names, `;`-separated.
    pub signed: String,
}

fn chosen(name: &str, choice: SignedHeaders) -> bool {
    match choice {
        SignedHeaders::All => true,
        SignedHeaders::Minimum => {
            name == "host" || name == "content-type" || name.starts_with("x-amz-")
        }
    }
}

/// Trimmed, with each run of white space (a folded line too) as one space.
fn value(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl Canonical {
    pub fn build(method: &str, target: &Target<'_>, headers: &Headers, options: Options) -> Self {
        let mut named: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for (name, text) in headers.iter() {
            let name = name.trim().to_ascii_lowercase();
            if chosen(&name, options.signed_headers) {
                named.entry(name).or_default().push(value(text));
            }
        }
        let lines: Vec<String> = named
            .iter()
            .map(|(name, values)| format!("{name}:{}\n", values.join(",")))
            .collect();
        let names: Vec<&str> = named.keys().map(String::as_str).collect();
        let head = format!(
            "{method}\n{}\n{}",
            canonical_path(target.path, options.normalize_path),
            canonical_query(target.query)
        );
        Canonical {
            head,
            headers: lines.concat(),
            signed: names.join(";"),
        }
    }

    /// The whole canonical request, for a payload with this hash.
    pub fn text(&self, payload_hash: &str) -> String {
        format!(
            "{}\n{}\n{}\n{payload_hash}",
            self.head, self.headers, self.signed
        )
    }
}
