//! Reading and changing messages: which message a name refers to, flow
//! variables that write into a message, the AssignMessage-style mutator,
//! form bodies, text encodings, JSON paths, `{name}` patterns and the
//! source/output plumbing of the format conversion policies.

mod conversion_io;
pub mod form;
mod json_path;
mod message_mutator;
mod message_ref;
mod pattern_extractor;
mod text_encoding;
pub(crate) mod variable_writer;

pub use conversion_io::{ConversionIo, IoError};
pub use json_path::JsonPath;
pub use message_mutator::{MessageMutator, MutateError};
pub use message_ref::{MessageRef, ResponseFrom};
pub use pattern_extractor::{PatternExtractor, PatternStyle};
pub use text_encoding::{decode_bytes, encode_bytes, normalize_name};
pub use variable_writer::{
    remove_variable, set_variable, try_set_variable, variable_text, MessageReach,
};
