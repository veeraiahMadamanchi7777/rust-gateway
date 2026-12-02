//! The faults of the backend call, with Apigee's names and codes.

use gw_core::ports::HttpError;
use gw_core::Fault;

const PREFIX: &str = "messaging.adaptors.http.flow";

pub fn unavailable(name: &str) -> Fault {
    let message = "The Service is temporarily unavailable";
    Fault::new(name, &format!("{PREFIX}.{name}"), 503, message)
}

pub fn gateway_timeout() -> Fault {
    let code = format!("{PREFIX}.GatewayTimeout");
    Fault::new("GatewayTimeout", &code, 504, "Gateway Timeout")
}

/// The client paused longer than `io.timeout.millis` while sending its
/// request.
pub fn request_timeout() -> Fault {
    let code = "protocol.http.RequestTimeout";
    Fault::new("RequestTimeout", code, 408, "Request Timeout")
}

/// A buffered body over its limit: 413 for the client's request, 502
/// for the backend's response.
pub fn too_big(status: u16) -> Fault {
    let code = "protocol.http.TooBigBody";
    Fault::new("TooBigBody", code, status, "Body buffer overflow")
}

fn handshake_failed(reason: &str) -> Fault {
    let code = format!("{PREFIX}.SslHandshakeFailed");
    let message = format!("SSL Handshake failed {reason}");
    Fault::new("SslHandshakeFailed", &code, 503, &message)
}

/// `<AwsSigV4>` found no credential where it was told to look; the
/// reason names the variable, never a value. Gateway-only.
pub fn credentials_missing(reason: &str) -> Fault {
    let name = "AwsSigV4CredentialsMissing";
    let message = format!("AWS Signature Version 4: {reason}");
    Fault::new(name, &format!("{PREFIX}.{name}"), 500, &message)
}

pub fn error_response(status: u16) -> Fault {
    let message = format!("The backend answered with status {status}");
    let code = format!("{PREFIX}.ErrorResponseCode");
    Fault::new("ErrorResponseCode", &code, status, &message)
}

pub fn of_io(error: HttpError) -> Fault {
    match error {
        HttpError::Tls(reason) => handshake_failed(&reason),
        HttpError::TooBig => too_big(502),
        HttpError::Timeout(_) => gateway_timeout(),
        HttpError::Connect(_) | HttpError::Io(_) => unavailable("ServiceUnavailable"),
    }
}
