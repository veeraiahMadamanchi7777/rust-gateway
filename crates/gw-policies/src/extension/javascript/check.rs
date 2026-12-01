//! Compiles each script when the bundle is deployed, so one that does not
//! parse is refused then, with its file and line, and not on a request.

use super::error::thrown;
use rquickjs::{CatchResultExt, Context, Function, Runtime};

/// The line and the engine's message when `source` does not compile.
/// The script is only compiled, as the body of a function; it never runs.
pub fn compile_error(source: &str) -> Option<(usize, String)> {
    let runtime = Runtime::new().ok()?;
    let context = Context::full(&runtime).ok()?;
    context.with(|js| {
        let wrapped = format!("(function () {{\n{source}\n}})");
        let compiled = super::engine::sloppy::<Function>(&js, &wrapped).catch(&js);
        let error = thrown(&js, compiled.err()?, 0);
        let line = error.line.map_or(1, |line| line.saturating_sub(1).max(1));
        Some((line, error.message))
    })
}
