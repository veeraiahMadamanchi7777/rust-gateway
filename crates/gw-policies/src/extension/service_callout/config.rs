use super::balancer::Balancer;
use gw_core::ports::LocalProxy;
use gw_core::ConfigError;
use gw_domain::sigv4::AwsSigV4;
use gw_domain::SslInfo;
use gw_expr::Template;
use gw_kit::ElementReader;
use std::sync::Arc;
use std::time::Duration;

const DEFAULT_TIMEOUT_MS: i64 = 55_000;
const DEFAULT_SUCCESS_CODES: &str = "1xx,2xx,3xx";

/// Where the call goes.
pub enum Route {
    /// `<URL>`, which may hold `{variable}` references.
    Url(Template),
    /// `<LoadBalancer>` over target servers, plus `<Path>`.
    Pool {
        balancer: Arc<Balancer>,
        path: Template,
    },
    /// `<LocalTargetConnection>`: a proxy of the same environment.
    Local(LocalProxy),
}

/// The `<HTTPTargetConnection>` or `<LocalTargetConnection>`, and the
/// `<Timeout>`, of a ServiceCallout.
pub struct Connection {
    pub route: Route,
    /// `<HTTPTargetConnection>/<SSLInfo>`.
    pub ssl: Option<SslInfo>,
    /// `<HTTPTargetConnection>/<Authentication>/<AwsSigV4>` (gateway-only).
    pub sigv4: Option<AwsSigV4>,
    pub timeout: Duration,
    success_codes: Vec<String>,
}

fn local(local: ElementReader<'_>) -> Result<Route, ConfigError> {
    if let Some(proxy) = local.text("APIProxy") {
        return Ok(Route::Local(LocalProxy::Named {
            proxy: proxy.to_string(),
            endpoint: local.text("ProxyEndpoint").map(str::to_string),
        }));
    }
    let path = local.text("Path");
    let path = path.ok_or_else(|| local.error("APIProxy", "or <Path> is required"))?;
    Ok(Route::Local(LocalProxy::Path(path.to_string())))
}

fn http(connection: ElementReader<'_>) -> Result<Route, ConfigError> {
    if let Some(load_balancer) = connection.child("LoadBalancer") {
        let path = connection.template("Path")?;
        return Ok(Route::Pool {
            balancer: Arc::new(Balancer::parse(load_balancer)?),
            path: path.unwrap_or_else(|| Template::parse("").expect("an empty template")),
        });
    }
    let url = connection.template("URL")?;
    let url = url.ok_or_else(|| connection.error("URL", "URLMissing: is missing or empty"))?;
    Ok(Route::Url(url))
}

fn property(connection: Option<ElementReader<'_>>, name: &str) -> Option<String> {
    let properties = connection?.child("Properties")?;
    let mut all = properties.element().children_named("Property");
    all.find(|p| p.attr("name") == Some(name))
        .map(|p| p.text.clone())
}

impl Connection {
    pub fn parse(reader: ElementReader<'_>) -> Result<Self, ConfigError> {
        let connection = reader.child("HTTPTargetConnection");
        let route = match (connection, reader.child("LocalTargetConnection")) {
            (Some(connection), _) => http(connection)?,
            (None, Some(connection)) => local(connection)?,
            (None, None) => {
                let problem = "ConnectionInfoMissing: or <LocalTargetConnection> is required";
                return Err(reader.error("HTTPTargetConnection", problem));
            }
        };
        let timeout = reader.integer("Timeout")?.unwrap_or(DEFAULT_TIMEOUT_MS);
        if timeout <= 0 {
            let problem = "InvalidTimeoutValue: must be greater than zero";
            return Err(reader.error("Timeout", problem));
        }
        let ssl = connection.and_then(|c| c.child("SSLInfo"));
        let ssl = ssl.map(|ssl| SslInfo::parse(ssl.element())).transpose();
        let ssl = ssl.map_err(|problem| reader.error("SSLInfo", &problem))?;
        let sigv4 = connection.and_then(|c| c.child("Authentication"));
        let sigv4 = sigv4.map(|a| AwsSigV4::parse_authentication(a.element()));
        let sigv4 = sigv4.transpose();
        let sigv4 = sigv4.map_err(|problem| reader.error("HTTPTargetConnection", &problem))?;
        let codes = property(connection, "success.codes");
        let codes = codes.unwrap_or_else(|| DEFAULT_SUCCESS_CODES.into());
        Ok(Connection {
            route,
            ssl,
            sigv4,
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
