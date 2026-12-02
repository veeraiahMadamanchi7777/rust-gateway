//! The configuration files `rust-gateway apply` reads, in the layout of
//! the Apigee Maven config plugin (`examples/config/apigee`):
//! `config/org/{apiProducts,developers,developerApps,importKeys,kvms}.json`
//! and `config/env/<env>/{targetServers,kvms,flowhooks}.json`.

use super::Files;
use serde_json::{json, Value};
use std::collections::BTreeMap;

/// A configuration record a jump or the core adds.
#[derive(Debug, Clone, PartialEq)]
pub enum Record {
    /// An environment key value map: name and entries.
    Kvm(String, Vec<(String, String)>),
    /// An API product, as the management API takes it.
    Product(Value),
    /// A key value map of another environment than the import's:
    /// environment, name and entries.
    EnvKvm(String, String, Vec<(String, String)>),
    /// A developer, as the management API takes it (by `email`).
    Developer(Value),
    /// An app of the developer with this e-mail.
    App(String, Value),
    /// An imported key of the developer with this e-mail: `name` (the
    /// app), `consumerKey`, `consumerSecret`, `apiProducts`. A secret:
    /// written to `importKeys.json` only.
    Key(String, Value),
}

fn kvm(name: String, entries: Vec<(String, String)>) -> Value {
    let entry: Vec<Value> = entries
        .into_iter()
        .map(|(name, value)| json!({"name": name, "value": value}))
        .collect();
    json!({"name": name, "entry": entry})
}

/// Everything that goes to `config/`.
#[derive(Debug, Default, Clone)]
pub struct Config {
    pub target_servers: Vec<Value>,
    pub kvms: Vec<Value>,
    pub flowhooks: Vec<Value>,
    pub products: Vec<Value>,
    pub developers: Vec<Value>,
    /// By developer e-mail.
    pub apps: BTreeMap<String, Vec<Value>>,
    /// By developer e-mail. Secrets: these files only.
    pub keys: BTreeMap<String, Vec<Value>>,
    /// Key value maps of other environments, by environment.
    pub env_kvms: BTreeMap<String, Vec<Value>>,
}

fn named(list: &[Value], name: &Value) -> bool {
    list.iter().any(|item| item["name"] == *name)
}

impl Config {
    pub fn add(&mut self, record: Record) {
        match record {
            Record::Kvm(name, _) if named(&self.kvms, &Value::String(name.clone())) => {}
            Record::Kvm(name, entries) => self.kvms.push(kvm(name, entries)),
            Record::Product(product) => {
                if !named(&self.products, &product["name"]) {
                    self.products.push(product);
                }
            }
            Record::EnvKvm(env, name, entries) => {
                let maps = self.env_kvms.entry(env).or_default();
                maps.push(kvm(name, entries));
            }
            Record::Developer(developer) => {
                let known = self
                    .developers
                    .iter()
                    .any(|d| d["email"] == developer["email"]);
                if !known {
                    self.developers.push(developer);
                }
            }
            Record::App(email, app) => self.apps.entry(email).or_default().push(app),
            Record::Key(email, key) => self.keys.entry(email).or_default().push(key),
        }
    }

    /// Add target servers, once each by name.
    pub fn add_servers(&mut self, servers: Vec<Value>) {
        for server in servers {
            if !named(&self.target_servers, &server["name"]) {
                self.target_servers.push(server);
            }
        }
    }

    /// Attach a shared flow at a flow hook point.
    pub fn hook(&mut self, point: &str, shared_flow: &str) {
        self.flowhooks.push(json!({
            "flowHookPoint": point,
            "sharedFlow": shared_flow,
            "continueOnError": false,
        }));
    }

    /// The files, under `config/`. Empty kinds are not written.
    pub fn write(&self, env: &str, files: &mut Files) {
        let mut put = |path: String, value: Value| {
            let empty = value.as_array().is_some_and(Vec::is_empty)
                || value.as_object().is_some_and(serde_json::Map::is_empty);
            if !empty {
                let text = serde_json::to_string_pretty(&value).expect("JSON");
                files.insert(format!("config/{path}"), text + "\n");
            }
        };
        put("org/apiProducts.json".into(), json!(self.products));
        put("org/developers.json".into(), json!(self.developers));
        put("org/developerApps.json".into(), json!(self.apps));
        put("org/importKeys.json".into(), json!(self.keys));
        let env_dir = format!("env/{env}");
        put(
            format!("{env_dir}/targetServers.json"),
            json!(self.target_servers),
        );
        let mut here = self.kvms.clone();
        for (other, maps) in &self.env_kvms {
            match other == env {
                true => here.extend(maps.iter().cloned()),
                false => put(format!("env/{other}/kvms.json"), json!(maps)),
            }
        }
        put(format!("{env_dir}/kvms.json"), json!(here));
        put(format!("{env_dir}/flowhooks.json"), json!(self.flowhooks));
    }
}
