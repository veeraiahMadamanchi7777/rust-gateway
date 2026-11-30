/// Why a bundle could not be loaded.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum LoadError {
    /// The path could not be read, or the archive could not be opened.
    #[error("{path}: {message}")]
    Io { path: String, message: String },
    /// The path was read but holds no API proxy or shared flow bundle.
    #[error("{path}: not a bundle: {message}")]
    NotABundle { path: String, message: String },
    /// A configuration file is not well-formed XML or YAML.
    #[error("{file}: {message}")]
    Parse { file: String, message: String },
    /// A configuration file is well-formed but its content is wrong.
    #[error("{file}: {element}: {message}")]
    Model {
        file: String,
        element: String,
        message: String,
    },
}

impl LoadError {
    pub(crate) fn io(path: impl std::fmt::Display, error: impl std::fmt::Display) -> Self {
        LoadError::Io {
            path: path.to_string(),
            message: error.to_string(),
        }
    }

    pub(crate) fn not_a_bundle(path: impl std::fmt::Display, message: &str) -> Self {
        LoadError::NotABundle {
            path: path.to_string(),
            message: message.to_string(),
        }
    }
}
