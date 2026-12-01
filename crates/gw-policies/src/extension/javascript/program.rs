//! A policy's scripts as one program: the include files and the main
//! script become the body of one function, compiled once per engine.

use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

/// Where the program starts in the engine's one source name. The object
/// model's own code is far shorter, so a line above this is a script's.
pub const FIRST_LINE: usize = 10_000;

/// The arguments of the program function: the object model, by name.
const HEADER: &str =
    "(function (context, request, response, crypto, print, properties, httpClient, Request) {\n";

struct File {
    name: String,
    /// The program line its first line is on.
    start: usize,
    lines: usize,
}

pub struct Program {
    /// Which compiled copy an engine holds; unique per policy instance.
    pub id: u64,
    pub text: String,
    files: Vec<File>,
    /// The `properties` object as JSON.
    pub properties: String,
    pub time_limit: Duration,
}

impl Program {
    /// `sources` are `(file name, text)` in the order they run.
    pub fn new(sources: &[(String, String)], properties: String, time_limit: Duration) -> Self {
        static NEXT_ID: AtomicU64 = AtomicU64::new(1);
        let mut text = "\n".repeat(FIRST_LINE);
        text.push_str(HEADER);
        let mut files = Vec::new();
        let mut line = FIRST_LINE + 2;
        for (name, source) in sources {
            let lines = source.lines().count().max(1);
            files.push(File {
                name: name.clone(),
                start: line,
                lines,
            });
            text.push_str(source);
            text.push_str("\n;\n");
            line += source.matches('\n').count() + 2;
        }
        text.push_str("})");
        Program {
            id: NEXT_ID.fetch_add(1, Ordering::Relaxed),
            text,
            files,
            properties,
            time_limit,
        }
    }

    /// The file and the line in it of a program line.
    pub fn locate(&self, line: usize) -> Option<(&str, usize)> {
        let file = self
            .files
            .iter()
            .rev()
            .find(|file| line >= file.start && line < file.start + file.lines + 1)?;
        Some((&file.name, (line - file.start + 1).min(file.lines)))
    }
}
