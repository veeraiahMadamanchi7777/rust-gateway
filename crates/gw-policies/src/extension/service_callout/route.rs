//! Where one call goes: the URL (or each load balancer attempt) with its
//! TLS options, and the flow variables the page documents for it.

use super::call::{full_url, Attempt, Destination};
use super::config::{Connection, Route};
use super::tls::{self, TlsSource};
use gw_core::{Message, MessageContext, Services};
use gw_kit::render_checked;

/// A URL without its scheme and authority.
fn request_uri(url: &str) -> &str {
    let rest = url.split_once("://").map_or(url, |(_, rest)| rest);
    rest.find(['/', '?']).map_or("/", |start| &rest[start..])
}

/// The attempts of one call. Errors are reasons, as text.
async fn attempts(
    connection: &Connection,
    ctx: &MessageContext,
    services: &Services,
    (message, ignore_unresolved): (&Message, bool),
) -> Result<Vec<Attempt>, String> {
    let render = |template| {
        let rendered = render_checked(template, ctx, ignore_unresolved);
        rendered.map_err(|name| format!("unresolved variable {name}"))
    };
    let mut attempts = Vec::new();
    match &connection.route {
        Route::Url(url) => {
            let url = full_url(&render(url)?, message);
            let source = TlsSource::Element(connection.ssl.as_ref());
            let tls = tls::options(source, &url, ctx, services).await?;
            attempts.push(Attempt {
                member: 0,
                url,
                tls,
            });
        }
        Route::Pool { balancer, path } => {
            let path = render(path)?;
            for (member, server) in balancer.attempts(services).await? {
                let url = full_url(&(server.base_url() + &path), message);
                let tls = tls::options(TlsSource::Server(server), &url, ctx, services).await?;
                attempts.push(Attempt { member, url, tls });
            }
        }
        Route::Local(_) => {}
    }
    Ok(attempts)
}

/// Where the call goes, with `servicecallout.requesturi`,
/// `servicecallout.<policy>.target.url` and, over TLS,
/// `servicecallout.<policy>.expectedcn` set.
pub async fn destination(
    connection: &Connection,
    policy: &str,
    ctx: &mut MessageContext,
    request: (&Message, bool),
) -> Result<Destination, String> {
    let (message, _) = request;
    if let Route::Local(proxy) = &connection.route {
        ctx.set("servicecallout.requesturi", message.uri());
        return Ok(Destination::Local(proxy.clone()));
    }
    let services = ctx.services().map_err(|f| f.message)?;
    let attempts = attempts(connection, ctx, &services, request).await?;
    let first = &attempts[0];
    ctx.set(
        &format!("servicecallout.{policy}.target.url"),
        first.url.as_str(),
    );
    ctx.set("servicecallout.requesturi", request_uri(&first.url));
    if let Some(options) = &first.tls {
        let name = format!("servicecallout.{policy}.expectedcn");
        ctx.set(&name, tls::expected_cn(options, &first.url));
    }
    let balancer = match &connection.route {
        Route::Pool { balancer, .. } => Some(balancer.clone()),
        _ => None,
    };
    Ok(Destination::Http { attempts, balancer })
}
