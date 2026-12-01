//! TLS for a callout: the connection's `<SSLInfo>`, or the `sSLInfo` of
//! the target server a load balancer picked, resolved against the
//! environment's keystores, truststores and references (the same
//! `gw_domain::SslInfo` the runtime uses for targets).

use gw_core::ports::TlsOptions;
use gw_core::{MessageContext, Services};
use gw_domain::entities::TlsStores;
use gw_domain::SslInfo;
use gw_domain::TargetServerRecord;

/// What decides TLS for one attempt.
pub enum TlsSource<'a> {
    Element(Option<&'a SslInfo>),
    Server(&'a TargetServerRecord),
}

/// The host of an absolute URL, without the port.
fn host(url: &str) -> &str {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    let authority = &rest[..rest.find(['/', '?']).unwrap_or(rest.len())];
    authority
        .rsplit_once(':')
        .map_or(authority, |(host, _)| host)
}

/// The options for an attempt at `url`, or `None` when the call is plain
/// HTTP or HTTPS with the default trust (no `SSLInfo` to apply).
pub async fn options(
    source: TlsSource<'_>,
    url: &str,
    ctx: &MessageContext,
    services: &Services,
) -> Result<Option<TlsOptions>, String> {
    let parsed;
    let (info, default_on) = match source {
        TlsSource::Element(info) => (info, url.starts_with("https://")),
        TlsSource::Server(server) => {
            parsed = server.ssl.as_ref().map(SslInfo::from_json).transpose()?;
            (parsed.as_ref(), server.tls)
        }
    };
    let Some(info) = info.filter(|info| info.enabled(ctx, default_on)) else {
        return Ok(None);
    };
    let (org, env) = (&services.organization, &services.environment);
    let stores = TlsStores::load(services.entities.as_ref(), org, env).await;
    let stores = stores.map_err(|e| format!("keystores: {e}"))?;
    info.resolve(ctx, &stores).map(Some)
}

/// `servicecallout.<policy>.expectedcn`: the common name the certificate
/// is checked against.
pub fn expected_cn(options: &TlsOptions, url: &str) -> String {
    let named = options.common_name.as_deref();
    named.unwrap_or_else(|| host(url)).to_string()
}
