//! Strategies that turn the text of a configuration file into an
//! [`Element`] tree and back: one for XML, one for YAML.

mod raw;
mod xml;
mod yaml;
mod yaml_read;
mod yaml_write;

use gw_core::Element;

pub use xml::XmlSource;
pub use yaml::YamlSource;

/// A configuration file that is not well-formed.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{0}")]
pub struct ElementError(pub String);

/// Reads and writes one configuration file format.
pub trait ElementSource: Sync {
    fn parse(&self, text: &str) -> Result<Element, ElementError>;
    fn render(&self, element: &Element) -> String;
}
