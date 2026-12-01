use gw_core::ConfigError;

/// A refusal carrying the name Apigee gives the deployment error, such as
/// `NothingToExtract`, followed by what is wrong.
pub fn deploy_error(policy: &str, name: &str, problem: &str) -> ConfigError {
    ConfigError::new(policy, format!("{name}: {problem}"))
}
