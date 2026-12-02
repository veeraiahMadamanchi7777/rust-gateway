//! Validating a message against the specification. Each check returns the
//! reason the message does not conform.

mod body;
mod operation;
mod params;
mod response;
mod security;

use super::config::Options;
use super::spec::Spec;
use super::subject::Subject;

/// Validate the subject; the error is the reason for Apigee's `Failed`.
pub fn validate(spec: &Spec, subject: &Subject, options: &Options) -> Result<(), String> {
    let operation = operation::find(spec, subject)?;
    let message = subject.message;
    if subject.response {
        return response::validate(spec, &operation, message, options);
    }
    security::validate(spec, &operation, message)?;
    params::validate(spec, &operation, message, options)?;
    body::request(spec, &operation, message, options)
}
