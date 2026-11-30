//! Reads `<HTTPTargetConnection>`: URL or LoadBalancer, Path, SSLInfo,
//! Properties and HealthMonitor.

use super::pool::Pool;
use super::properties::TargetProperties;
use super::ssl_info::SslInfo;
use super::{health, pool_config, TargetContext};
use gw_core::Element;
use gw_expr::Template;
use std::sync::Arc;

pub enum Upstream {
    /// A fixed URL, which may hold `{variable}` references.
    Url(Template),
    /// Named target servers behind a load balancer, plus `<Path>`.
    Pool { pool: Arc<Pool>, path: Template },
}

pub struct HttpTarget {
    pub upstream: Upstream,
    pub properties: TargetProperties,
    /// The endpoint's own `<SSLInfo>`; a target server's comes first.
    pub ssl: Option<Arc<SslInfo>>,
}

fn template(text: &str) -> Result<Template, String> {
    Template::parse(text).map_err(|e| e.to_string())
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
    let ssl = connection
        .child("SSLInfo")
        .map(SslInfo::parse)
        .transpose()?;
    Ok(HttpTarget {
        upstream: upstream(connection, targets)?,
        properties: TargetProperties::parse(connection)?,
        ssl: ssl.map(Arc::new),
    })
}

impl HttpTarget {
    /// The target of a route rule's `<URL>`: no flows, default properties.
    pub fn direct(url: &str) -> Result<HttpTarget, String> {
        Ok(HttpTarget {
            upstream: Upstream::Url(template(url)?),
            properties: TargetProperties::defaults(),
            ssl: None,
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
