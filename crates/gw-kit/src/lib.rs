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

mod value_source;

pub use value_source::ValueSource;
