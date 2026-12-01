//! Network-facing settings: CORS response headers.

mod cors_headers;

pub use cors_headers::{apply_cors_response_headers, CORS_VARS};
