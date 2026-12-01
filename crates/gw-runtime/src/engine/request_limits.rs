//! The system limits on a message's request line and headers: 10 KB for
//! the request URL, 60 KB for the request headers and for the response
//! headers of a target.

use gw_core::{Fault, Message};

const KILOBYTE: usize = 1024;
const URL_LIMIT: usize = 10 * KILOBYTE;
const HEADERS_LIMIT: usize = 60 * KILOBYTE;

/// Headers as they go on the wire: `name: value\r\n`.
pub fn header_bytes(message: &Message) -> usize {
    let sizes = message.headers.iter().map(|(n, v)| n.len() + v.len() + 4);
    sizes.sum()
}

pub fn too_big_headers(status: u16) -> Fault {
    let code = "protocol.http.TooBigHeaders";
    Fault::new("TooBigHeaders", code, status, "Request headers are too big")
}

/// The headers of a target's response, before it is used.
pub fn check_response(response: &Message) -> Result<(), Fault> {
    match header_bytes(response) > HEADERS_LIMIT {
        true => Err(too_big_headers(502)),
        false => Ok(()),
    }
}

pub fn check_request(request: &Message) -> Result<(), Fault> {
    if request.uri().len() > URL_LIMIT {
        let code = "protocol.http.TooBigLine";
        return Err(Fault::new(
            "TooBigLine",
            code,
            414,
            "Request line is too big",
        ));
    }
    match header_bytes(request) > HEADERS_LIMIT {
        true => Err(too_big_headers(431)),
        false => Ok(()),
    }
}
