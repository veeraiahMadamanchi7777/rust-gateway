//! The files of an AWS API Gateway import: the OpenAPI export, and the
//! AWS CLI's JSON output beside it (stages, domain names, base path
//! mappings, API keys, usage plans), each under its own file name.

use crate::GatewayWorld;
use cucumber::gherkin::Step;
use cucumber::given;
use gateway::import::Source;

#[given("this AWS export:")]
fn export(world: &mut GatewayWorld, step: &Step) {
    let text = world.docstring(step);
    world.import.source = Some((Source::Aws, text));
}

/// Another file of the export, named as the AWS CLI's output was saved.
#[given(expr = "the AWS file {string}:")]
fn file(world: &mut GatewayWorld, name: String, step: &Step) {
    let text = world.docstring(step);
    world.import.more.push((name, text));
}
