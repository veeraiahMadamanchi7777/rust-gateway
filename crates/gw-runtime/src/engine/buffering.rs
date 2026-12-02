//! Where a streamed body becomes a buffered one. A body is buffered, up
//! to the endpoint's limit, before the flows of an endpoint that does not
//! have streaming enabled; an endpoint with `request.streaming.enabled`
//! or `response.streaming.enabled` passes it on unread, and its policies
//! see an empty body.

use super::exchange::{Flight, State};
use crate::limits::DEFAULT_LIMIT;
use crate::target::{faults, TargetProperties};
use gw_core::ports::{read_all, BodyReader, BodyStream, HttpError};
use gw_core::Fault;
use std::time::Duration;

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

/// The client's body, cut off with 408 when no data arrives for `idle`.
struct Paced {
    body: BodyStream,
    idle: Duration,
}

#[async_trait::async_trait]
impl BodyReader for Paced {
    async fn chunk(&mut self) -> Option<Result<Vec<u8>, String>> {
        match tokio::time::timeout(self.idle, self.body.chunk()).await {
            Ok(chunk) => chunk,
            Err(_) => Some(Err(TIMED_OUT.to_string())),
        }
    }
}

const TIMED_OUT: &str = "the client stopped sending its request";

async fn buffer_request(state: &mut State, limit: usize, idle: Duration) -> Result<(), Fault> {
    if let Some(body) = state.bodies.request.take() {
        let paced = Box::new(Paced { body, idle });
        state.ctx.request.body = match read(paced, limit, 413).await {
            Err(fault) if fault.message.ends_with(TIMED_OUT) => Err(faults::request_timeout()),
            other => other,
        }?;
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
        false => buffer_request(state, properties.request_limit, properties.io_timeout).await,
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
        false => {
            let properties = &flight.endpoint.properties;
            buffer_request(state, properties.request_limit, properties.io_timeout).await
        }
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
    state.ctx.response_mut().body = read(body, limit, 502).await?;
    state.ctx.response_mut().headers.remove("content-length");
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
