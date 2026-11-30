//! Builds the typed model from a bundle's files.

mod assemble;
mod documents;
mod fault;
mod flow;
mod proxy_endpoint;
mod shared_flow;
mod steps;
mod target_endpoint;

use crate::bundle::{Bundle, BundleContent};
use crate::error::LoadError;
use crate::source::{source_for, BundleKind, BundleSource};
use std::path::Path;

/// A mistake in a configuration file; the caller adds the file name.
#[derive(Debug)]
pub(crate) struct ModelError {
    pub element: String,
    pub message: String,
}

impl ModelError {
    fn new(element: impl Into<String>, message: impl Into<String>) -> Self {
        ModelError {
            element: element.into(),
            message: message.into(),
        }
    }
}

type Res<T> = Result<T, ModelError>;

/// Load an API proxy or shared flow bundle from a directory or a zip file.
pub fn load_bundle(path: impl AsRef<Path>) -> Result<Bundle, LoadError> {
    load_from(source_for(path)?.as_ref())
}

/// Load a bundle from any source of bundle files.
pub fn load_from(source: &dyn BundleSource) -> Result<Bundle, LoadError> {
    let raw = source.read()?;
    let documents = documents::parse(&raw)?;
    let resources = documents::resources(&raw);
    let content = match raw.kind {
        BundleKind::ApiProxy => BundleContent::Proxy(assemble::api_proxy(&documents, resources)?),
        BundleKind::SharedFlow => {
            BundleContent::SharedFlow(assemble::shared_flow_bundle(&documents, resources)?)
        }
    };
    Ok(Bundle { content, documents })
}
