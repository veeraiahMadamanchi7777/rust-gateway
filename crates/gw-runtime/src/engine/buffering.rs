//! Where a streamed body becomes a buffered one. A body is buffered, up
//! to the endpoint's limit, before the flows of an endpoint that does not
//! have streaming enabled; an endpoint with `request.streaming.enabled`
//! or `response.streaming.enabled` passes it on unread, and its policies
//! see an empty body.

use super::exchange::{Flight, State};
use crate::limits::DEFAULT_LIMIT;
use crate::target::{faults, TargetProperties};
use gw_core::ports::{read_all, BodyStream, HttpError};
use gw_core::Fault;

/// `status` is what a body over the limit gives.
async fn read(body: BodyStream, limit: usize, status: u16) -> Result<Vec<u8>, Fault> {
    read_all(body, limit).await.map_err(|error| match error {
        error if error.is_too_big() => faults::too_big(status),
        HttpError::Io(reason) if status == 413 => {
            let code = "protocol.http.BadRequest";
            Fault::new("BadRequest", code, 400, &reason)
        }
        other => faults::of_io(other),
    })
}

async fn buffer_request(state: &mut State, limit: usize) -> Result<(), Fault> {
    if let Some(body) = state.bodies.request.take() {
        state.ctx.request.body = read(body, limit, 413).await?;
    }
    Ok(())
}

/// Before the proxy endpoint's request flow. With `X-Forwarded-For`,
/// the client's address is appended to the header of that name.
pub async fn proxy_request(flight: Flight<'_>, state: &mut State) -> Result<(), Fault> {
    let properties = &flight.endpoint.properties;
    if properties.x_forwarded_for {
        forwarded_for(state);
    }
    match properties.request_streaming {
        true => Ok(()),
        false => buffer_request(state, properties.request_limit).await,
    }
}

/// Before the target endpoint's request flow; `target` is absent for a
/// target that has no properties of its own.
pub async fn target_request(
    flight: Flight<'_>,
    state: &mut State,
    target: Option<&TargetProperties>,
) -> Result<(), Fault> {
    match target.is_some_and(|t| t.request_streaming) {
        true => Ok(()),
        false => buffer_request(state, flight.endpoint.properties.request_limit).await,
    }
}

/// Before the proxy endpoint's response flow.
pub async fn proxy_response(flight: Flight<'_>, state: &mut State) -> Result<(), Fault> {
    if flight.endpoint.properties.response_streaming {
        return Ok(());
    }
    let Some(body) = state.bodies.response.take() else {
        return Ok(());
    };
    let target = state.target.map(|i| &flight.proxy.target_endpoints[i]);
    let properties = target.and_then(|t| t.connection.properties());
    let limit = properties.map_or(DEFAULT_LIMIT, |p| p.response_limit);
    state.ctx.response.body = read(body, limit, 502).await?;
    state.ctx.response.headers.remove("content-length");
    Ok(())
}

fn forwarded_for(state: &mut State) {
    use gw_core::Variables;
    let ip = state.ctx.get("client.ip").map(|v| v.to_string());
    let headers = &mut state.ctx.request.headers;
    let sent = headers.get("x-forwarded-for").map(str::to_string);
    let value = match (sent, ip.unwrap_or_default()) {
        (Some(sent), ip) => format!("{sent}, {ip}"),
        (None, ip) => ip,
    };
    headers.set("X-Forwarded-For", &value);
}
