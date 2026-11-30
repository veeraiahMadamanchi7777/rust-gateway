//! Message templates: literal text with `{variable}`, `{variable:default}`
//! and `{function(args)}` references.
//!
//! Text in braces that is not a variable reference or a function call (for
//! example a JSON object) is kept as literal text.

mod parse;
mod render;

use crate::functions::TemplateFn;
use gw_core::Variables;

#[derive(Debug, thiserror::Error, PartialEq)]
#[error("invalid template `{template}`: {message}")]
pub struct TemplateError {
    pub template: String,
    pub message: String,
}

#[derive(Debug, Clone)]
enum Segment {
    Literal(String),
    Var {
        name: String,
        default: Option<String>,
    },
    /// The function is resolved once, when the template is parsed.
    Func {
        call: TemplateFn,
        args: Vec<Arg>,
    },
}

#[derive(Debug, Clone)]
enum Arg {
    Literal(String),
    Var(String),
}

/// A parsed template, ready to render against flow variables.
#[derive(Debug, Clone)]
pub struct Template {
    source: String,
    segments: Vec<Segment>,
}

impl Template {
    pub fn parse(source: &str) -> Result<Template, TemplateError> {
        let segments = parse::segments(source).map_err(|message| TemplateError {
            template: source.to_string(),
            message,
        })?;
        Ok(Template {
            source: source.to_string(),
            segments,
        })
    }

    pub fn source(&self) -> &str {
        &self.source
    }

    /// True when the template has no variable or function references.
    pub fn is_literal(&self) -> bool {
        self.segments
            .iter()
            .all(|s| matches!(s, Segment::Literal(_)))
    }

    /// Render the template. An unresolved variable becomes an empty string
    /// unless the reference gives a default.
    pub fn render(&self, vars: &dyn Variables) -> String {
        render::render(&self.segments, vars)
    }
}

/// Two templates are equal when their source text is equal.
impl PartialEq for Template {
    fn eq(&self, other: &Self) -> bool {
        self.source == other.source
    }
}
