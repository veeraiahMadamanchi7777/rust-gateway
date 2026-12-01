//! Reusable building blocks for policies and the runtime. Anything two
//! features need lives here, one concept per file.

mod reader;

pub use reader::ElementReader;

mod fault_catalog;
pub mod form;
mod message_ref;
mod pattern_extractor;
mod strict_template;

pub use fault_catalog::FaultDef;
pub use message_ref::MessageRef;
pub use pattern_extractor::{PatternExtractor, PatternStyle};
pub use strict_template::{render_checked, render_strict};

mod inner_content;
mod message_mutator;
mod variable_writer;

pub use inner_content::inner_content;
pub use message_mutator::{MessageMutator, MutateError};
pub use variable_writer::set_variable;

mod conversion_io;

pub use conversion_io::{ConversionIo, IoError};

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

mod json_path;
mod source_message;

pub use json_path::JsonPath;
pub use source_message::source_message;

mod text_encoding;

pub use text_encoding::{decode_bytes, encode_bytes, normalize_name};

mod flow_signals;

pub use flow_signals::SKIP_TO_RESPONSE;

mod cors_headers;

pub use cors_headers::{apply_cors_response_headers, CORS_VARS};

pub mod entities;

mod per_instance;

pub use per_instance::PerInstance;

mod http_date;

pub use http_date::parse_http_date;

mod target_server;

pub use target_server::TargetServerRecord;

mod java_date_format;
mod time_zone;

pub use java_date_format::JavaDateFormat;
pub use time_zone::TimeZone;
pub mod entity_cache;
pub mod kvm_cache;
mod xpath;

pub use xpath::{XPath, XValue, XmlDoc, XmlNode};

mod ssl_info;

pub use ssl_info::SslInfo;
