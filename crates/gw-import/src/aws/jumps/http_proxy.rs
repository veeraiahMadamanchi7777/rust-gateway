//! An `http_proxy` integration: the request goes to the integration URI
//! as it came (the reader has made the URI the route's target), with the
//! headers and query parameters the integration sets, and, when it says
//! so, another verb. Templates and integration responses do not apply to
//! a proxy integration.

use super::params;
use crate::prelude::*;

pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    let ignored = ["passthroughBehavior", "responses", "payloadFormatVersion"];
    cfg.covered(&ignored);
    cfg.covered(&["cacheNamespace"]);
    cfg.defaults(&[("timeoutInMillis", "29000"), ("timeoutInMillis", "30000")]);
    cfg.defaults(&[("cacheKeyParameters", "[]")]);
    params::verb(cfg, out);
    params::request(cfg, out)
}
