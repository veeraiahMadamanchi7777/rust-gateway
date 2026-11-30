use super::{Diagnostic, ValidationRule};
use crate::bundle::{Bundle, Role};
use crate::describe::describe;

/// Every proxy endpoint has a `<BasePath>` that starts with `/` and whose
/// first segment is not a wildcard.
pub struct BasePath;

impl ValidationRule for BasePath {
    fn id(&self) -> &'static str {
        "base-path"
    }

    fn check(&self, bundle: &Bundle, out: &mut Vec<Diagnostic>) {
        for doc in bundle.documents_of(Role::ProxyEndpoint) {
            let connection = doc.element.child("HTTPProxyConnection");
            let base_path = connection.and_then(|c| c.child_text("BasePath"));
            if let Some(message) = problem(base_path) {
                let path = format!("{}/HTTPProxyConnection/BasePath", describe(&doc.element));
                out.push(Diagnostic::new(self.id(), doc, &path, message));
            }
        }
    }
}

fn problem(base_path: Option<&str>) -> Option<String> {
    let Some(base_path) = base_path else {
        return Some("a proxy endpoint needs a base path".to_string());
    };
    let Some(rest) = base_path.strip_prefix('/') else {
        return Some(format!("the base path `{base_path}` must start with `/`"));
    };
    let first = rest.split('/').next().unwrap_or_default();
    first
        .starts_with('*')
        .then(|| format!("the base path `{base_path}` must not start with a wildcard segment"))
}
