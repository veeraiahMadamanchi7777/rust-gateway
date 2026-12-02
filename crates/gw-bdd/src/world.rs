//! What one scenario holds: the running gateway (started on first use),
//! the request being prepared, the last responses, the inline bundle and
//! the `${name}` values steps have set.

use crate::expand::expand;
use crate::harness::Running;
use crate::inline::InlineBundle;
use crate::reply::Reply;
use cucumber::gherkin::Step;
use gateway::migrate::Report;
use gw_core::Message;
use serde_json::Value;
use std::collections::BTreeMap;

#[derive(cucumber::World, Default)]
pub struct GatewayWorld {
    running: Option<Running>,
    /// Values for `${name}` placeholders.
    pub vars: BTreeMap<String, String>,
    /// Headers and body for the requests that follow.
    pub headers: Vec<(String, String)>,
    pub body: Option<String>,
    /// The last response from the traffic port.
    pub response: Option<Reply>,
    /// The status of every response of the scenario, in order.
    pub statuses: Vec<u16>,
    /// The last reply from the management API.
    pub management: Option<(u16, Value)>,
    pub inline: InlineBundle,
    /// The last deployment: the revision, or why it was refused.
    pub deployment: Option<Result<String, String>>,
    /// The last `migrate-check` report.
    pub report: Option<Report>,
    /// A second gateway on the same Redis, and the Redis itself.
    pub cluster: Option<crate::cluster::Cluster>,
    /// The last page read from the management listener's `/metrics`.
    pub metrics: Option<Reply>,
    /// What the backend answers once its queue is empty.
    pub backend_reply: Option<Message>,
    /// The scenario's syslog server, once a step has started one.
    pub syslog: Option<crate::syslog::SyslogServer>,
    /// A second gateway on the same data directory, when a step started one.
    pub second: Option<crate::second::Second>,
    /// The last `validate` run.
    pub validation: Option<gateway::validate::Outcome>,
    /// The scenario's output directory for `convert`, and the last
    /// conversion: the number of files written, or why it was refused.
    pub out_dir: Option<tempfile::TempDir>,
    pub conversion: Option<Result<usize, String>>,
    /// The last `apply` run, and the directory of configuration files
    /// the scenario wrote.
    pub applied: Option<Result<gateway::apply::Applied, String>>,
    pub config_dir: Option<tempfile::TempDir>,
    /// The export of an import scenario and what the import wrote.
    pub import: crate::steps::import::ImportRun,
    /// Things a step started that must live as long as the scenario.
    kept: Vec<Box<dyn std::any::Any + Send>>,
    /// The test CA and TLS backend of a TLS scenario.
    pub tls: crate::tls_fixture::TlsFixture,
    /// How long the last shutdown took, and whether the request in
    /// flight during it got no response.
    pub shutdown_took: Option<std::time::Duration>,
    pub in_flight_cut_off: bool,
}

impl std::fmt::Debug for GatewayWorld {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GatewayWorld")
            .field("vars", &self.vars)
            .field("response", &self.response)
            .field("statuses", &self.statuses)
            .field("management", &self.management)
            .field("deployment", &self.deployment)
            .finish_non_exhaustive()
    }
}

impl GatewayWorld {
    /// The scenario's gateway and mock backend, started on first use.
    pub async fn gw(&mut self) -> &Running {
        if self.running.is_none() {
            let running = Running::start().await;
            self.vars.insert("backend".into(), running.backend.url());
            let port = running.backend.addr().port().to_string();
            self.vars.insert("backend.port".into(), port);
            self.running = Some(running);
        }
        self.running.as_ref().expect("just started")
    }

    /// Use `running` as the scenario's gateway; only before first use.
    pub fn adopt(&mut self, running: Running) {
        assert!(self.running.is_none(), "the gateway has already started");
        self.vars.insert("backend".into(), running.backend.url());
        self.running = Some(running);
    }

    /// `text` with the scenario's `${name}` values filled in.
    pub fn expand(&self, text: &str) -> String {
        expand(text, &self.vars)
    }

    /// The step's docstring, expanded.
    pub fn docstring(&self, step: &Step) -> String {
        let text = step.docstring.as_ref().expect("the step needs a docstring");
        self.expand(text.trim_matches('\n'))
    }

    /// The step's two-column table as pairs, expanded. A first row of
    /// `name | value` is taken as a heading.
    pub fn pairs(&self, step: &Step) -> Vec<(String, String)> {
        let table = step.table.as_ref().expect("the step needs a table");
        let rows = table.rows.iter().filter(|row| row[0] != "name");
        rows.map(|row| (self.expand(&row[0]), self.expand(&row[1])))
            .collect()
    }

    /// Keep `thing` alive until the scenario ends.
    pub fn keep(&mut self, thing: Box<dyn std::any::Any + Send>) {
        self.kept.push(thing);
    }

    pub fn last_response(&self) -> &Reply {
        self.response.as_ref().expect("no request was sent yet")
    }

    /// Send a request with the prepared headers and body and keep the reply.
    pub async fn send(&mut self, verb: &str, path: &str) {
        let (path, headers, body) = (self.expand(path), self.headers.clone(), self.body.clone());
        let reply = self
            .gw()
            .await
            .send(verb, &path, &headers, body.as_deref())
            .await;
        self.statuses.push(reply.status);
        self.response = Some(reply);
    }
}
