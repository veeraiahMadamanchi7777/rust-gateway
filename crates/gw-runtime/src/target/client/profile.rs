//! One hyper client (and so one connection pool) for one set of
//! connection options.

use super::tls;
use crate::body::Outgoing;
use gw_core::ports::{ConnectOptions, HttpError};
use hyper_rustls::{FixedServerNameResolver, HttpsConnector, HttpsConnectorBuilder};
use hyper_util::client::legacy::connect::HttpConnector;
use hyper_util::client::legacy::Client;
use hyper_util::rt::TokioExecutor;
use std::time::Duration;
use tokio_rustls::rustls::pki_types::ServerName;

pub type Pooled = Client<HttpsConnector<HttpConnector>, Outgoing>;

/// Apigee's default for `keepalive.timeout.millis`.
const KEEPALIVE: Duration = Duration::from_millis(60_000);

/// The name the peer certificate is checked against instead of the host.
fn fixed_name(options: &ConnectOptions) -> Result<Option<ServerName<'static>>, HttpError> {
    let name = options.tls.as_ref().and_then(|t| t.common_name.clone());
    let Some(name) = name else {
        return Ok(None);
    };
    let parsed = ServerName::try_from(name.clone());
    let parsed = parsed.map_err(|_| HttpError::tls(&format!("bad CommonName `{name}`")))?;
    Ok(Some(parsed))
}

pub fn build(options: &ConnectOptions, connect_timeout: Duration) -> Result<Pooled, HttpError> {
    let mut connector = HttpConnector::new();
    connector.set_connect_timeout(Some(options.connect_timeout.unwrap_or(connect_timeout)));
    connector.set_nodelay(true);
    connector.enforce_http(false);
    let config = tls::config(options.tls.as_ref()).map_err(|e| HttpError::tls(&e))?;
    let builder = HttpsConnectorBuilder::new()
        .with_tls_config(config)
        .https_or_http();
    let builder = match fixed_name(options)? {
        Some(name) => builder.with_server_name_resolver(FixedServerNameResolver::new(name)),
        None => builder,
    };
    let connector = builder.enable_all_versions().wrap_connector(connector);
    let mut client = Client::builder(TokioExecutor::new());
    client.pool_idle_timeout(options.keepalive_timeout.unwrap_or(KEEPALIVE));
    Ok(client.build(connector))
}
