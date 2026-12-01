//! One hyper client (and so one connection pool) for one set of
//! connection options.

use super::tls;
use crate::body::Outgoing;
use gw_core::ports::{ConnectOptions, HttpError};
use hyper_rustls::{HttpsConnector, HttpsConnectorBuilder};
use hyper_util::client::legacy::connect::HttpConnector;
use hyper_util::client::legacy::Client;
use hyper_util::rt::TokioExecutor;
use std::time::Duration;

pub type Pooled = Client<HttpsConnector<HttpConnector>, Outgoing>;

/// Apigee's default for `keepalive.timeout.millis`.
const KEEPALIVE: Duration = Duration::from_millis(60_000);

pub fn build(options: &ConnectOptions, connect_timeout: Duration) -> Result<Pooled, HttpError> {
    let mut connector = HttpConnector::new();
    connector.set_connect_timeout(Some(options.connect_timeout.unwrap_or(connect_timeout)));
    connector.set_nodelay(true);
    connector.enforce_http(false);
    let config = tls::config(options.tls.as_ref()).map_err(|e| HttpError::tls(&e))?;
    let builder = HttpsConnectorBuilder::new()
        .with_tls_config(config)
        .https_or_http();
    let connector = builder.enable_all_versions().wrap_connector(connector);
    let mut client = Client::builder(TokioExecutor::new());
    client.pool_idle_timeout(options.keepalive_timeout.unwrap_or(KEEPALIVE));
    Ok(client.build(connector))
}
