//! The JWT policies: DecodeJWT, VerifyJWT and GenerateJWT, for signed
//! tokens (JWS). Encrypted tokens (JWE) are not supported.

mod claims;
pub mod decode;
mod faults;
pub mod generate;
mod keys;
mod time;
mod token_source;
mod vars;
pub mod verify;
mod verify_claims;
