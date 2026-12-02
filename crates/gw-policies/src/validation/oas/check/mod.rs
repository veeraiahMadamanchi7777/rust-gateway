//! Validating a message against the specification. Each check returns the
//! reason the message does not conform.

mod operation;
mod params;
mod security;

use super::config::Options;
use super::spec::Spec;
use super::subject::Subject;

/// Validate the subject; the error is the reason for Apigee's `Failed`.
pub fn validate(spec: &Spec, subject: &Subject, options: &Options) -> Result<(), String> {
    let operation = operation::find(spec, subject)?;
    if subject.response {
        return Ok(());
    }
    security::validate(spec, &operation, subject.message)?;
    params::validate(spec, &operation, subject.message, options)
}
