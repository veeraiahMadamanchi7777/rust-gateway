//! Files of the repository as `${name}` values, for scenarios that need
//! a long value such as a PEM key inside inline Apigee XML.

use crate::harness::repo_path;
use crate::GatewayWorld;
use cucumber::given;

/// The path is relative to the repository root. The text is kept
/// without its trailing newline.
#[given(expr = "the file {string} is kept as {string}")]
fn keep_file(world: &mut GatewayWorld, path: String, name: String) {
    let text = std::fs::read_to_string(repo_path(&path));
    let text = text.unwrap_or_else(|e| panic!("{path}: {e}"));
    world.vars.insert(name, text.trim_end().to_string());
}
