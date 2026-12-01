//! Network-facing settings: TLS (`SSLInfo`) and CORS response headers.

mod cors_headers;
mod ssl_info;

pub use cors_headers::{apply_cors_response_headers, CORS_VARS};
pub use ssl_info::SslInfo;
