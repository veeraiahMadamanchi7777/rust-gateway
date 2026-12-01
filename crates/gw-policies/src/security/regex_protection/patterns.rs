//! The `<Pattern>` elements of one screened place, and the deployment
//! errors the reference page documents (`#deployment-errors`).

use gw_core::ConfigError;
use gw_kit::ElementReader;
use regex::Regex;

/// A documented deployment error: its message, then its name.
pub fn error(policy: &str, code: &str, detail: &str) -> ConfigError {
    ConfigError::new(
        policy,
        format!("RegularExpressionProtection {policy}: {detail} ({code})"),
    )
}

/// The compiled patterns of an element; at least one is required. The
/// text is the element's trimmed text with XML entities and CDATA
/// already resolved by the loader, and matching is case sensitive unless
/// the pattern carries `(?i)`.
pub fn patterns(policy: &str, holder: &ElementReader) -> Result<Vec<Regex>, ConfigError> {
    let context = holder.element().name.as_str();
    let compiled: Vec<Regex> = holder
        .children("Pattern")
        .map(|pattern| {
            let text = pattern.element().text.as_str();
            let detail = format!("Invalid Regular Expression {text}, Context {context}");
            Regex::new(text).map_err(|_| error(policy, "InvalidRegularExpression", &detail))
        })
        .collect::<Result<_, _>>()?;
    match compiled.is_empty() {
        true => {
            let detail = format!("No patterns to enforce in {context}");
            Err(error(policy, "NoPatternsToEnforce", &detail))
        }
        false => Ok(compiled),
    }
}
