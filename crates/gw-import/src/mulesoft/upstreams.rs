//! What the kit needs of an upstream: whether two are the same, the
//! upstream of a path under it, and the weighted servers of a
//! `route-weighted` binding.

use super::paths::join;
use crate::model::{Algorithm, Server, Servers, Upstream};

/// True when both send calls to the same place.
pub fn same(a: &Upstream, b: &Upstream) -> bool {
    format!("{a:?}") == format!("{b:?}")
}

/// The upstream of the calls under `rest`, a path below `upstream`'s.
pub fn extended(upstream: &Upstream, rest: &str) -> Upstream {
    match upstream {
        Upstream::Url(url) => Upstream::Url(format!("{}{rest}", url.trim_end_matches('/'))),
        Upstream::Servers(servers) => {
            let path = join(&servers.path, rest);
            Upstream::Servers(Servers {
                path,
                ..servers.clone()
            })
        }
    }
}

/// True when `prefix` is a whole-segment prefix of `path`.
pub fn under(path: &str, prefix: &str) -> bool {
    prefix == "/" || path.starts_with(&format!("{prefix}/"))
}

pub fn slug(path: &str) -> String {
    let keep = |c: char| if c.is_ascii_alphanumeric() { c } else { '-' };
    path.chars().map(keep).collect()
}

/// `https://h.example.com:8443` as the host and port of a target server.
fn server(origin: &str, weight: u32) -> Option<Server> {
    let (scheme, rest) = origin.split_once("://")?;
    let default = if scheme == "https" { 443 } else { 80 };
    let (host, port) = match rest.rsplit_once(':') {
        Some((host, port)) => (host, port.parse().ok()?),
        None => (rest, default),
    };
    let host = host.to_string();
    Some(Server { host, port, weight })
}

/// Weighted target servers at `origins` (with their weights), all
/// called with `path`; `None` when an origin is not `scheme://host[:port]`
/// or the origins mix `http` and `https`.
pub fn weighted(name: &str, origins: &[(String, u32)], path: &str) -> Option<Upstream> {
    let tls = origins.first()?.0.starts_with("https://");
    if origins
        .iter()
        .any(|(o, _)| o.starts_with("https://") != tls)
    {
        return None;
    }
    let servers = origins.iter().map(|(o, w)| server(o, *w));
    let servers = servers.collect::<Option<Vec<Server>>>()?;
    Some(Upstream::Servers(Servers {
        name: name.to_string(),
        tls,
        path: join("/", path),
        algorithm: Algorithm::Weighted,
        servers,
    }))
}
