//! API proxy and shared flow bundles: the typed model, the XML and YAML
//! element sources, the directory and zip bundle sources, the loader that
//! builds the model, the validation rules and the format converter.

mod build;
mod bundle;
mod convert;
mod describe;
mod element;
mod equality;
mod error;
mod format;
pub mod model;
mod source;
mod tokens;
mod validate;

pub use build::{load_bundle, load_from};
pub use bundle::{Bundle, BundleContent, Document, Role};
pub use convert::convert;
pub use element::{ElementError, ElementSource, XmlSource, YamlSource};
pub use error::LoadError;
pub use format::Format;
pub use model::*;
pub use source::{source_for, BundleKind, BundleSource, DirSource, MemorySource, RawBundle};
pub use source::{zip_bundle, zip_directory, ZipSource};
/// The former name of [`TokenPath`]; `gw_kit::XPath` is the XPath
/// engine policies query documents with.
#[doc(hidden)]
pub use tokens::TokenPath as XPath;
pub use tokens::{apply_tokens, TokenPath, TokenReport};
pub use validate::UniquePolicyNames;
pub use validate::{default_rules, validate, validate_with, Diagnostic, ValidationRule};
pub use validate::{BasePath, RouteTargetExists, StepPolicyExists, SupportedPolicies};
