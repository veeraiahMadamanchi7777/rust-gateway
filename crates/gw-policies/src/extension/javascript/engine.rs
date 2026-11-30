use super::bindings;
use gw_core::{Message, MessageContext};
use rquickjs::{CatchResultExt, CaughtError, Context, Ctx, Function, Runtime, Value};
use std::cell::RefCell;
use std::rc::Rc;
use std::time::{Duration, Instant};

const PRELUDE: &str = include_str!("prelude.js");

/// What a policy runs: its include files and main script in order, the
/// `properties` object as JSON, and the time limit.
pub struct Script {
    pub sources: Vec<String>,
    pub properties: String,
    pub time_limit: Duration,
}

pub enum ScriptError {
    /// The script ran past the time limit and was stopped.
    TimeLimit,
    /// The script threw, with the error as text.
    Failed(String),
}

/// Run a script against the message context. Changes the script made
/// before failing are kept.
pub fn run(script: &Script, policy: &str, ctx: &mut MessageContext) -> Result<(), ScriptError> {
    // The script's native functions need shared ownership of the context
    // while it runs; it is moved back out afterwards.
    let placeholder = MessageContext::new(Message::default());
    let shared = Rc::new(RefCell::new(std::mem::replace(ctx, placeholder)));
    let started = Instant::now();
    let result = evaluate(script, policy, shared.clone(), started);
    *ctx = match Rc::try_unwrap(shared) {
        Ok(cell) => cell.into_inner(),
        Err(still_shared) => still_shared.borrow().clone(),
    };
    result.map_err(|error| match started.elapsed() > script.time_limit {
        true => ScriptError::TimeLimit,
        false => ScriptError::Failed(error),
    })
}

fn evaluate(
    script: &Script,
    policy: &str,
    shared: Rc<RefCell<MessageContext>>,
    started: Instant,
) -> Result<(), String> {
    let runtime = Runtime::new().map_err(|e| e.to_string())?;
    let limit = script.time_limit;
    runtime.set_interrupt_handler(Some(Box::new(move || started.elapsed() > limit)));
    let context = Context::full(&runtime).map_err(|e| e.to_string())?;
    let policy = policy.to_string();
    context.with(|js| {
        let native = move |op: String, a: String, b: String, c: String| {
            let mut ctx = shared.borrow_mut();
            bindings::dispatch(&mut ctx, &policy, &op, [&a, &b, &c])
        };
        install(&js, native, &script.properties).map_err(|e| e.to_string())?;
        for source in std::iter::once(PRELUDE).chain(script.sources.iter().map(String::as_str)) {
            js.eval::<Value, _>(source).catch(&js).map_err(describe)?;
        }
        Ok(())
    })
}

fn install<'js>(
    js: &Ctx<'js>,
    native: impl Fn(String, String, String, String) -> Option<String> + 'js,
    properties: &str,
) -> rquickjs::Result<()> {
    let globals = js.globals();
    globals.set("__gw", Function::new(js.clone(), native)?)?;
    globals.set("__properties", properties)
}

/// A thrown error as `Name: message`, the way a script author sees it.
fn describe(error: CaughtError<'_>) -> String {
    let CaughtError::Exception(exception) = &error else {
        return error.to_string();
    };
    let name: String = exception
        .get("name")
        .unwrap_or_else(|_| "Error".to_string());
    format!("{name}: {}", exception.message().unwrap_or_default())
}
