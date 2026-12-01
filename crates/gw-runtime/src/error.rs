use gw_core::ConfigError;

/// Why a deployment could not be built. The snapshot in service is kept.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum DeployError {
    #[error("{bundle}: {source}")]
    Policy {
        bundle: String,
        #[source]
        source: ConfigError,
    },
    #[error("{bundle}: step refers to policy `{policy}`, which the bundle does not define")]
    UnknownPolicy { bundle: String, policy: String },
    #[error(
        "proxy {proxy}: route rule `{rule}` names target endpoint `{target}`, which is missing"
    )]
    UnknownTarget {
        proxy: String,
        rule: String,
        target: String,
    },
    #[error("proxy {proxy}, target endpoint {target}: {message}")]
    Target {
        proxy: String,
        target: String,
        message: String,
    },
    #[error("proxy {proxy}, proxy endpoint {endpoint}: {message}")]
    Endpoint {
        proxy: String,
        endpoint: String,
        message: String,
    },
    #[error("environment group {group} names environment `{environment}`, which is missing")]
    UnknownEnvironment { group: String, environment: String },
    #[error("base path `{base_path}` is used by both {first} and {second}")]
    BasePathConflict {
        base_path: String,
        first: String,
        second: String,
    },
    #[error("could not read the store: {0}")]
    Store(String),
}
