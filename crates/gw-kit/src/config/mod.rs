//! Reading policy configuration: typed elements, `ref`-or-value fields,
//! templates that must resolve, and content kept as written.

mod inner_content;
mod reader;
mod ref_or_value;
mod strict_template;

pub use inner_content::inner_content;
pub use reader::ElementReader;
pub use ref_or_value::RefOrValue;
pub use strict_template::{render_checked, render_strict};
