//! What a script threw, read out of the engine.

use super::program::FIRST_LINE;
use rquickjs::{CaughtError, Ctx, Function, Value};

#[derive(Debug, Default)]
pub struct Thrown {
    /// The error type (`ReferenceError`), when an error object was thrown.
    pub name: Option<String>,
    pub message: String,
    /// The program line, when the engine knows it.
    pub line: Option<usize>,
    /// Raised by the object model, not by the script's own code.
    pub host: bool,
    /// Raised for reaching what scripts may not use.
    pub security: bool,
}

/// The first line number a stack trace gives for the engine's source
/// name: `at f (eval_script:10004:3)` or `at eval_script:10004:3`.
fn line_in(stack: &str, minimum: usize) -> Option<usize> {
    let mut rest = stack;
    while let Some(at) = rest.find("eval_script:") {
        rest = &rest[at + "eval_script:".len()..];
        let digits: String = rest.chars().take_while(char::is_ascii_digit).collect();
        match digits.parse::<usize>() {
            Ok(line) if line >= minimum => return Some(line),
            _ => {}
        }
    }
    None
}

/// A thrown value that is not an error object, as `String(value)`.
fn text_of<'js>(js: &Ctx<'js>, value: &Value<'js>) -> String {
    let string: rquickjs::Result<Function> = js.globals().get("String");
    let text = string.and_then(|f| f.call::<_, String>((value.clone(),)));
    text.unwrap_or_else(|_| "an exception".to_string())
}

/// Read a caught error. `minimum_line` leaves out stack frames of the
/// object model's own code.
pub fn thrown<'js>(js: &Ctx<'js>, error: CaughtError<'js>, minimum_line: usize) -> Thrown {
    match &error {
        CaughtError::Exception(exception) => {
            let flag = |name: &str| exception.get::<_, bool>(name).unwrap_or(false);
            let stack = exception.stack().unwrap_or_default();
            Thrown {
                name: exception.get("name").ok(),
                message: exception.message().unwrap_or_default(),
                line: line_in(&stack, minimum_line),
                host: flag("gwHost"),
                security: flag("gwSecurity"),
            }
        }
        CaughtError::Value(value) => Thrown {
            message: text_of(js, value),
            ..Thrown::default()
        },
        CaughtError::Error(error) => Thrown {
            message: error.to_string(),
            ..Thrown::default()
        },
    }
}

/// As [`thrown`], for an error of a script (not of the object model).
pub fn in_script<'js>(js: &Ctx<'js>, error: CaughtError<'js>) -> Thrown {
    thrown(js, error, FIRST_LINE)
}
