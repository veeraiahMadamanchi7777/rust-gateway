use super::{Diagnostic, ValidationRule};
use crate::bundle::{Bundle, Document, Role};
use crate::describe::describe;
use std::collections::BTreeMap;

/// No two policy files share a file name (apart from the extension) or a
/// `name` attribute.
pub struct UniquePolicyNames;

impl ValidationRule for UniquePolicyNames {
    fn id(&self) -> &'static str {
        "unique-policy-names"
    }

    fn check(&self, bundle: &Bundle, out: &mut Vec<Diagnostic>) {
        let mut names: BTreeMap<&str, &Document> = BTreeMap::new();
        let mut stems: BTreeMap<&str, &Document> = BTreeMap::new();
        for doc in bundle.documents_of(Role::Policy) {
            let name = doc.element.attr("name").unwrap_or_default();
            let clash = [
                first_use(&mut names, name, doc).map(|first| ("policy name", name, first)),
                first_use(&mut stems, stem(doc), doc)
                    .map(|first| ("policy file name", stem(doc), first)),
            ];
            for (what, value, first) in clash.into_iter().flatten() {
                let message = format!("the {what} `{value}` is already used by {}", first.path);
                out.push(Diagnostic::new(
                    self.id(),
                    doc,
                    &describe(&doc.element),
                    message,
                ));
            }
        }
    }
}

/// Record `key` as used by `doc`; if it was taken, return who took it.
fn first_use<'a>(
    seen: &mut BTreeMap<&'a str, &'a Document>,
    key: &'a str,
    doc: &'a Document,
) -> Option<&'a Document> {
    match seen.get(key) {
        Some(first) => Some(first),
        None => {
            seen.insert(key, doc);
            None
        }
    }
}

/// The file name without directory and extension.
fn stem(doc: &Document) -> &str {
    let file = doc.path.rsplit('/').next().unwrap_or_default();
    file.rsplit_once('.').map_or(file, |(stem, _)| stem)
}
