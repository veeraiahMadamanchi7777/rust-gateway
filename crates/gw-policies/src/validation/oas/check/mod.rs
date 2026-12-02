//! Validating a message against the specification. Each check returns the
//! reason the message does not conform.

mod operation;

use super::config::Options;
use super::spec::Spec;
use super::subject::Subject;

/// Validate the subject; the error is the reason for Apigee's `Failed`.
pub fn validate(spec: &Spec, subject: &Subject, _options: &Options) -> Result<(), String> {
    let _operation = operation::find(spec, subject)?;
    Ok(())
}
