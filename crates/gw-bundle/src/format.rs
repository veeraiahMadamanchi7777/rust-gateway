use crate::element::{ElementSource, XmlSource, YamlSource};

/// The two formats a configuration file can be written in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Xml,
    Yaml,
}

impl Format {
    /// The format of a file, from its extension; `None` when the file is
    /// not a configuration file.
    pub fn of_path(path: &str) -> Option<Format> {
        let (_, extension) = path.rsplit_once('.')?;
        match extension.to_ascii_lowercase().as_str() {
            "xml" => Some(Format::Xml),
            "yaml" | "yml" => Some(Format::Yaml),
            _ => None,
        }
    }

    /// The extension files in this format are written with.
    pub fn extension(self) -> &'static str {
        match self {
            Format::Xml => "xml",
            Format::Yaml => "yaml",
        }
    }

    /// The strategy that reads and writes this format.
    pub fn source(self) -> &'static dyn ElementSource {
        match self {
            Format::Xml => &XmlSource,
            Format::Yaml => &YamlSource,
        }
    }
}

impl std::str::FromStr for Format {
    type Err = String;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        match text.to_ascii_lowercase().as_str() {
            "xml" => Ok(Format::Xml),
            "yaml" | "yml" => Ok(Format::Yaml),
            other => Err(format!("unknown format `{other}`, expected xml or yaml")),
        }
    }
}
