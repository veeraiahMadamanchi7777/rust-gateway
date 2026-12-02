//! The JavaScript engines. An engine (a QuickJS runtime with the object
//! model installed and one policy's program compiled) is built the first
//! time a worker thread runs that policy and kept for the following
//! requests, so a request pays for a function call and not for an engine.

use super::error::{in_script, thrown, Thrown};
use super::host::Session;
use super::http_calls::{CalloutTls, HttpCalls};
use super::program::Program;
use gw_core::{Message, MessageContext};
use rquickjs::{CatchResultExt, Context, Ctx, Function, Persistent, Runtime, Value};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, OnceLock, Weak};
use std::time::Instant;

const PRELUDE: [&str; 4] = [
    include_str!("prelude/model.js"),
    include_str!("prelude/messages.js"),
    include_str!("prelude/http.js"),
    include_str!("prelude/run.js"),
];
/// A request may outlive the script's time limit by this much, so that
/// the limit (not the request's own timeout) is what stops a script that
/// waits too long.
const REQUEST_GRACE: std::time::Duration = std::time::Duration::from_secs(1);
/// The most memory one engine may use.
const MEMORY_LIMIT: usize = 256 * 1024 * 1024;

pub enum ScriptError {
    /// The script ran past the time limit and was stopped.
    TimeLimit,
    Thrown(Thrown),
}

type Shared = Rc<RefCell<Option<Session>>>;

/// Field order matters: the functions go before the context, the context
/// before the runtime.
struct Engine {
    run: Persistent<Function<'static>>,
    main: Persistent<Function<'static>>,
    context: Context,
    _runtime: Runtime,
    session: Shared,
    /// Milliseconds since `clock_start` after which the script is stopped.
    deadline: Arc<AtomicU64>,
    /// Dead once the policy this engine belongs to is dropped.
    policy: Weak<()>,
}

thread_local! {
    static ENGINES: RefCell<HashMap<u64, Engine>> = RefCell::new(HashMap::new());
}

fn millis_since_start(at: Instant) -> u64 {
    static START: OnceLock<Instant> = OnceLock::new();
    let start = *START.get_or_init(Instant::now);
    at.saturating_duration_since(start).as_millis() as u64
}

/// The bridge function scripts reach the gateway through. An error of
/// the object model comes back as text behind a NUL character.
fn bridge(session: Shared) -> impl Fn(String, String, String, String) -> Option<String> {
    move |op, a, b, c| {
        let mut session = session.borrow_mut();
        let session = session.as_mut()?;
        match session.dispatch(&op, [&a, &b, &c]) {
            Ok(result) => result.map(|json| json.to_string()),
            Err(problem) => Some(format!("\0{problem}")),
        }
    }
}

/// Evaluate as a classic script: not in strict mode, as scripts written
/// for Apigee expect (a variable assigned without `var` becomes global).
pub fn sloppy<'js, V: rquickjs::FromJs<'js>>(js: &Ctx<'js>, source: &str) -> rquickjs::Result<V> {
    let mut options = rquickjs::context::EvalOptions::default();
    options.strict = false;
    js.eval_with_options(source, options)
}

fn install<'js>(js: &Ctx<'js>, program: &Program, session: Shared) -> rquickjs::Result<()> {
    let globals = js.globals();
    globals.set("__gw", Function::new(js.clone(), bridge(session))?)?;
    globals.set("__properties", program.properties.as_str())?;
    js.eval::<Value, _>(PRELUDE.concat())?;
    Ok(())
}

impl Engine {
    fn build(program: &Program, policy: &Arc<()>) -> Result<Engine, Thrown> {
        let internal = |e: rquickjs::Error| Thrown {
            message: e.to_string(),
            ..Thrown::default()
        };
        let runtime = Runtime::new().map_err(internal)?;
        runtime.set_memory_limit(MEMORY_LIMIT);
        let deadline = Arc::new(AtomicU64::new(u64::MAX));
        let limit = deadline.clone();
        let past = move || millis_since_start(Instant::now()) > limit.load(Ordering::Relaxed);
        runtime.set_interrupt_handler(Some(Box::new(past)));
        let context = Context::full(&runtime).map_err(internal)?;
        let session = Shared::default();
        let (run, main) = context.with(|js| {
            let installed = install(&js, program, session.clone()).catch(&js);
            installed.map_err(|e| thrown(&js, e, 0))?;
            let run: Function = js.globals().get("__gwRun").map_err(internal)?;
            let main = sloppy::<Function>(&js, program.text.as_str()).catch(&js);
            let main = main.map_err(|e| in_script(&js, e))?;
            Ok::<_, Thrown>((Persistent::save(&js, run), Persistent::save(&js, main)))
        })?;
        Ok(Engine {
            run,
            main,
            context,
            _runtime: runtime,
            session,
            deadline,
            policy: Arc::downgrade(policy),
        })
    }

    fn call(&self) -> Result<(), Thrown> {
        self.context.with(|js| {
            let functions = (
                self.run.clone().restore(&js),
                self.main.clone().restore(&js),
            );
            let (Ok(run), Ok(main)) = functions else {
                return Err(Thrown::default());
            };
            let outcome = run.call::<_, ()>((main,)).catch(&js);
            outcome.map_err(|e| in_script(&js, e))
        })
    }
}

/// This thread's engine for a program, taken out of the cache while it
/// runs. Engines of policies that no longer exist are dropped on the way.
fn take(program: &Program, policy: &Arc<()>) -> Result<Engine, Thrown> {
    let cached = ENGINES.with(|engines| {
        let mut engines = engines.borrow_mut();
        engines.retain(|_, engine| engine.policy.strong_count() > 0);
        engines.remove(&program.id)
    });
    match cached {
        Some(engine) => Ok(engine),
        None => Engine::build(program, policy),
    }
}

/// Run a policy's program against the message context. Changes the
/// script made before failing are kept.
pub fn run(
    program: &Program,
    policy: (&str, &Arc<()>, CalloutTls),
    ctx: &mut MessageContext,
) -> Result<(), ScriptError> {
    let engine = take(program, policy.1).map_err(ScriptError::Thrown)?;
    let deadline = Instant::now() + program.time_limit;
    let client = ctx.services().ok().map(|services| services.http.clone());
    let http = HttpCalls::new(client, program.time_limit + REQUEST_GRACE, policy.2);
    let placeholder = MessageContext::new(Message::default());
    *engine.session.borrow_mut() = Some(Session {
        ctx: std::mem::replace(ctx, placeholder),
        policy: policy.0.to_string(),
        http,
        deadline,
    });
    let limit = millis_since_start(deadline);
    engine.deadline.store(limit, Ordering::Relaxed);
    let outcome = engine.call();
    engine.deadline.store(u64::MAX, Ordering::Relaxed);
    if let Some(session) = engine.session.borrow_mut().take() {
        *ctx = session.ctx;
    }
    match outcome {
        Ok(()) => {}
        // An engine stopped in the middle of a script is not used again.
        Err(_) if Instant::now() > deadline => return Err(ScriptError::TimeLimit),
        Err(thrown) => {
            keep(program.id, engine);
            return Err(ScriptError::Thrown(thrown));
        }
    }
    keep(program.id, engine);
    Ok(())
}

fn keep(id: u64, engine: Engine) {
    ENGINES.with(|engines| engines.borrow_mut().insert(id, engine));
}

/// How many engines this thread holds (for tests and the benchmark).
pub fn engines_on_this_thread() -> usize {
    ENGINES.with(|engines| engines.borrow().len())
}
