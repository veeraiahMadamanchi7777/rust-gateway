use super::deploy_error::deploy_error;
use gw_core::{ConfigError, Element};
use gw_kit::{PatternExtractor, PatternStyle};

/// How many `{name}` a pattern has; an error for a brace that is not
/// closed or holds no name. `%` makes the next character literal.
fn variables(pattern: &str) -> Result<usize, String> {
    let (mut count, mut chars) = (0, pattern.chars());
    while let Some(c) = chars.next() {
        if c == '%' {
            chars.next();
        } else if c == '{' {
            let rest = chars.as_str();
            let name = rest.split('}').next().unwrap_or_default();
            if !rest.contains('}') || name.trim().is_empty() || name.contains('{') {
                return Err(format!(
                    "the pattern `{pattern}` has a brace without a variable name"
                ));
            }
            chars = rest[name.len() + 1..].chars();
            count += 1;
        }
    }
    Ok(count)
}

/// The `<Pattern>` elements of one extraction element, compiled. Refused
/// with Apigee's `InvalidPattern` or `PatternWithoutVariable`.
pub fn compile(
    policy: &str,
    element: &Element,
    style: PatternStyle,
) -> Result<Vec<PatternExtractor>, ConfigError> {
    let parent = &element.name;
    let invalid = |problem: &str| {
        let problem = format!("in <{parent}>, {problem}");
        deploy_error(policy, "InvalidPattern", &problem)
    };
    let mut out = Vec::new();
    for pattern in element.children_named("Pattern") {
        let text = pattern.text.as_str();
        if variables(text).map_err(|e| invalid(&e))? == 0 {
            let problem = format!("the pattern `{text}` in <{parent}> names no variable");
            return Err(deploy_error(policy, "PatternWithoutVariable", &problem));
        }
        let ignore_case = pattern.bool_attr("ignoreCase", false);
        out.push(PatternExtractor::new(text, ignore_case, style).map_err(|e| invalid(&e))?);
    }
    if out.is_empty() {
        return Err(invalid("there is no <Pattern>"));
    }
    Ok(out)
}
