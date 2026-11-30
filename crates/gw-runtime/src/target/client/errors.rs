//! Sorts hyper's errors into the port's: a failed TLS handshake, a
//! connection that could not be made, a body over its limit, anything else.

use crate::body::BoxError;
use gw_core::ports::HttpError;
use http_body_util::LengthLimitError;
use std::error::Error;
use tokio_rustls::rustls;

/// The TLS error anywhere under `error`. An I/O error does not show
/// what it wraps as its source, so its inner error is followed instead.
fn tls_error(error: &(dyn Error + 'static)) -> Option<String> {
    let mut current = Some(error);
    while let Some(error) = current {
        if let Some(tls) = error.downcast_ref::<rustls::Error>() {
            return Some(tls.to_string());
        }
        let io = error.downcast_ref::<std::io::Error>();
        current = match io.and_then(|io| io.get_ref()) {
            Some(inner) => Some(inner),
            None => error.source(),
        };
    }
    None
}

pub fn of_call(error: hyper_util::client::legacy::Error) -> HttpError {
    if let Some(reason) = tls_error(&error) {
        return HttpError::tls(&reason);
    }
    if error.is_connect() {
        HttpError::Connect(error.to_string())
    } else {
        HttpError::Io(error.to_string())
    }
}

pub fn of_body(error: BoxError) -> HttpError {
    if error.downcast_ref::<LengthLimitError>().is_some() {
        return HttpError::too_big();
    }
    match tls_error(error.as_ref()) {
        Some(reason) => HttpError::tls(&reason),
        None => HttpError::Io(error.to_string()),
    }
}
