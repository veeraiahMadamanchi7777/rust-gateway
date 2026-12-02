//! Kong `zipkin` and `opentelemetry`: distributed tracing. Kong records
//! spans for each call and propagates trace headers to the upstream; the
//! gateway exports no spans, so this is not translated. What remains is
//! the gateway's own metrics and access log.

use crate::prelude::*;

pub fn jump(_cfg: &mut Fields, _out: &mut Out) -> Result<(), Skip> {
    Err(Skip::because(
        "the gateway exports no traces: Kong's spans and the trace headers it adds for the \
         upstream are lost; the nearest is the gateway's own `/metrics` page and access log, \
         whose `messageid` names each call",
    ))
}
