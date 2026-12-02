//! Kong `pre-function` (and `post-function`): Lua is never translated.
//! The code is copied into the report, phase by phase, to be rewritten by
//! hand (usually as a JavaScript policy).

use crate::prelude::*;

const PHASES: [&str; 7] = [
    "certificate", "rewrite", "access", "header_filter", "body_filter", "log", "ws_handshake",
];

pub fn jump(cfg: &mut Fields, _out: &mut Out) -> Result<(), Skip> {
    let mut code = Vec::new();
    for phase in PHASES {
        for chunk in cfg.strings(phase).unwrap_or_default() {
            code.push(format!("-- {phase}\n{}", chunk.trim_end()));
        }
    }
    Err(Skip::because(format!(
        "Lua code is not translated; rewrite it by hand, usually as a JavaScript policy:\n\
         ```lua\n{}\n```",
        code.join("\n")
    )))
}
