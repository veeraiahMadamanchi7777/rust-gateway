use gw_core::ConfigError;
use gw_expr::Template;
use gw_kit::ElementReader;
use std::time::Duration;

const DEFAULT_TIMEOUT_MS: i64 = 55_000;
const DEFAULT_SUCCESS_CODES: &str = "1xx,2xx,3xx";

/// The `<HTTPTargetConnection>` and `<Timeout>` of a ServiceCallout.
pub struct Connection {
    pub url: Template,
    pub timeout: Duration,
    success_codes: Vec<String>,
}

impl Connection {
    pub fn parse(reader: ElementReader<'_>) -> Result<Self, ConfigError> {
        if reader.child("LocalTargetConnection").is_some() {
            let problem = "is not supported by this gateway; use <HTTPTargetConnection>";
            return Err(reader.error("LocalTargetConnection", problem));
        }
        let Some(connection) = reader.child("HTTPTargetConnection") else {
            let problem = "ConnectionInfoMissing: the policy needs an <HTTPTargetConnection>";
            return Err(ConfigError::new_in(reader, problem));
        };
        let url = connection
            .template("URL")?
            .ok_or_else(|| connection.error("URL", "URLMissing: is missing or empty"))?;
        let timeout = reader.integer("Timeout")?.unwrap_or(DEFAULT_TIMEOUT_MS);
        if timeout <= 0 {
            let problem = "InvalidTimeoutValue: must be greater than zero";
            return Err(reader.error("Timeout", problem));
        }
        let property = |name: &str| {
            let properties = connection.child("Properties")?;
            let mut all = properties.element().children_named("Property");
            all.find(|p| p.attr("name") == Some(name))
                .map(|p| p.text.clone())
        };
        let codes = property("success.codes").unwrap_or_else(|| DEFAULT_SUCCESS_CODES.into());
        Ok(Connection {
            url,
            timeout: Duration::from_millis(timeout as u64),
            success_codes: codes.split(',').map(|c| c.trim().to_lowercase()).collect(),
        })
    }

    /// True when a response status counts as success (`2xx`, `404`, ...).
    pub fn is_success(&self, status: u16) -> bool {
        let status = status.to_string();
        let matches = |pattern: &String| {
            pattern.len() == status.len()
                && pattern
                    .chars()
                    .zip(status.chars())
                    .all(|(p, s)| p == 'x' || p == s)
        };
        self.success_codes.iter().any(matches)
    }
}

/// Config errors that are about the policy as a whole.
trait PolicyError {
    fn new_in(reader: ElementReader<'_>, problem: &str) -> ConfigError;
}

impl PolicyError for ConfigError {
    fn new_in(reader: ElementReader<'_>, problem: &str) -> ConfigError {
        let located = reader.error("HTTPTargetConnection", "");
        ConfigError::new(&located.policy, problem)
    }
}
