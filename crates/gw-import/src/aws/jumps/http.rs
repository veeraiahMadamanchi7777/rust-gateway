//! An `http` integration (not a proxy): the mapped headers and query
//! parameters are set on the request, pass-through templates need
//! nothing, and the integration responses' headers are set on the
//! response. AWS also drops what is not mapped and chooses the status;
//! both differences are reported.

use super::{params, responses, templates};
use crate::prelude::*;

const UNMAPPED: &str = "headers and query parameters the integration does not map are passed \
                        on too; AWS sends only the mapped ones";

pub fn jump(cfg: &mut Fields, out: &mut Out) -> Result<(), Skip> {
    cfg.covered(&["cacheNamespace"]);
    cfg.defaults(&[("timeoutInMillis", "29000"), ("timeoutInMillis", "30000")]);
    cfg.defaults(&[("cacheKeyParameters", "[]")]);
    cfg.defaults(&[
        ("passthroughBehavior", "when_no_match"),
        ("passthroughBehavior", "when_no_templates"),
    ]);
    templates::request(cfg)?;
    params::verb(cfg, out);
    params::request(cfg, out)?;
    responses::http(cfg, out)?;
    out.approximated(UNMAPPED);
    Ok(())
}
