//! Reads `<HTTPTargetConnection>`: URL or LoadBalancer, Path, Properties
//! and HealthMonitor.

use super::codes::CodeSet;
use super::pool::Pool;
use super::{health, pool_config, TargetContext};
use gw_core::Element;
use gw_expr::Template;
use std::sync::Arc;
use std::time::Duration;

const SUCCESS_CODES: &str = "1xx,2xx,3xx";
const IO_TIMEOUT_MILLIS: u64 = 55_000;
const CONNECT_TIMEOUT_MILLIS: u64 = 3_000;

pub enum Upstream {
    /// A fixed URL, which may hold `{variable}` references.
    Url(Template),
    /// Named target servers behind a load balancer, plus `<Path>`.
    Pool { pool: Arc<Pool>, path: Template },
}

pub struct HttpTarget {
    pub upstream: Upstream,
    /// `io.timeout.millis`: how long to wait for the response.
    pub io_timeout: Duration,
    /// `connect.timeout.millis`.
    pub connect_timeout: Duration,
    /// `success.codes`: any other status puts the request in the error flow.
    pub success: CodeSet,
}

fn template(text: &str) -> Result<Template, String> {
    Template::parse(text).map_err(|e| e.to_string())
}

fn property<'a>(connection: &'a Element, name: &str) -> Option<&'a str> {
    let properties = connection.child("Properties")?;
    let mut all = properties.children_named("Property");
    all.find(|p| p.attr("name") == Some(name))
        .map(|p| p.text.as_str())
}

fn millis(connection: &Element, name: &str, default: u64) -> Result<Duration, String> {
    let value = match property(connection, name) {
        Some(text) => text
            .trim()
            .parse()
            .map_err(|_| format!("{name} must be a number"))?,
        None => default,
    };
    Ok(Duration::from_millis(value))
}

fn upstream(connection: &Element, targets: &TargetContext) -> Result<Upstream, String> {
    if let Some(load_balancer) = connection.child("LoadBalancer") {
        let monitor = health::parse(connection.child("HealthMonitor"), &targets.http)?;
        let pool = pool_config::parse(load_balancer, targets.servers, monitor.is_some())?;
        let pool = Arc::new(pool);
        if let Some(monitor) = monitor {
            health::start(monitor, &pool);
        }
        let path = template(connection.child_text("Path").unwrap_or_default())?;
        return Ok(Upstream::Pool { pool, path });
    }
    let url = connection.child_text("URL");
    let url = url.ok_or("<HTTPTargetConnection> needs a <URL> or a <LoadBalancer>")?;
    Ok(Upstream::Url(template(url)?))
}

pub fn parse(connection: &Element, targets: &TargetContext) -> Result<HttpTarget, String> {
    let codes = property(connection, "success.codes").unwrap_or(SUCCESS_CODES);
    Ok(HttpTarget {
        upstream: upstream(connection, targets)?,
        io_timeout: millis(connection, "io.timeout.millis", IO_TIMEOUT_MILLIS)?,
        connect_timeout: millis(connection, "connect.timeout.millis", CONNECT_TIMEOUT_MILLIS)?,
        success: CodeSet::parse(codes)?,
    })
}

impl HttpTarget {
    /// The target of a route rule's `<URL>`: no flows, default properties.
    pub fn direct(url: &str) -> Result<HttpTarget, String> {
        Ok(HttpTarget {
            upstream: Upstream::Url(template(url)?),
            io_timeout: Duration::from_millis(IO_TIMEOUT_MILLIS),
            connect_timeout: Duration::from_millis(CONNECT_TIMEOUT_MILLIS),
            success: CodeSet::parse(SUCCESS_CODES)?,
        })
    }

    /// The configured URL or server list, for the `route.target` variable.
    pub fn label(&self) -> String {
        match &self.upstream {
            Upstream::Url(url) => url.source().to_string(),
            Upstream::Pool { pool, .. } => {
                let names: Vec<&str> = pool
                    .members
                    .iter()
                    .map(|m| m.server.name.as_str())
                    .collect();
                names.join(",")
            }
        }
    }
}
