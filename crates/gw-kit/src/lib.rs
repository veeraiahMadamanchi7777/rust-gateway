//! Reusable building blocks for policies and the runtime. Anything two
//! features need lives here, one concept per file.

mod reader;

pub use reader::ElementReader;

mod cache_key;
mod credential_source;
mod fault_spec;
mod jwt_codec;
mod rate_window;
mod ref_or_value;

pub use cache_key::{CacheKeyBuilder, CacheScope};
pub use credential_source::{form_param, form_params, strip_scheme, CredentialSource};
pub use fault_spec::{store_fault, FaultSpec};
pub use jwt_codec::{DecodedJwt, JwtCodec, JwtError, JwtKey};
pub use rate_window::{RateWindow, WindowCount, WindowKind};
pub use ref_or_value::RefOrValue;

pub mod civil_time;

mod assign_variable;

pub use assign_variable::{assign_variable, variable_text};

/// Set to true by a policy that has put a complete response in
/// `ctx.response` (a ResponseCache hit, a CORS preflight answer). The
/// runtime then skips the rest of the request flow and the target, and
/// continues with the response flow.
pub const SKIP_TO_RESPONSE: &str = "gateway.skip_to_response";

mod json_path;
mod source_message;

pub use json_path::JsonPath;
pub use source_message::source_message;

mod text_encoding;

pub use text_encoding::{decode_bytes, encode_bytes, normalize_name};
