use super::faults::{Failure, IMMUTABLE_VARIABLE, SET_VARIABLE_FAILED};
use gw_core::{MessageContext, Value};

/// Variables Apigee sets itself and no policy may overwrite.
const IMMUTABLE: [&str; 15] = [
    "apiproxy.name",
    "apiproxy.revision",
    "apiproxy.basepath",
    "client.ip",
    "client.host",
    "client.port",
    "client.scheme",
    "environment.name",
    "organization.name",
    "messageid",
    "proxy.name",
    "proxy.basepath",
    "proxy.pathsuffix",
    "proxy.url",
    "proxy.client.ip",
];

fn immutable(name: &str) -> bool {
    IMMUTABLE.contains(&name) || name.starts_with("system.")
}

/// Sets the extracted variables, with the policy's `<VariablePrefix>`.
pub struct Writer<'a> {
    prefix: Option<&'a str>,
    written: Vec<String>,
}

impl<'a> Writer<'a> {
    pub fn new(prefix: Option<&'a str>) -> Self {
        Writer {
            prefix,
            written: Vec::new(),
        }
    }

    /// Set one variable. A name nested under a variable this policy has
    /// just set (`var.color`, then `var.color.next`) cannot be set.
    pub fn set(
        &mut self,
        ctx: &mut MessageContext,
        name: &str,
        value: Value,
    ) -> Result<(), Failure> {
        let full = match self.prefix {
            Some(prefix) => format!("{prefix}.{name}"),
            None => name.to_string(),
        };
        if immutable(&full) {
            return Err(Failure::new(IMMUTABLE_VARIABLE, &[&full]));
        }
        let nested = |parent: &String| {
            let rest = full.strip_prefix(parent.as_str());
            rest.is_some_and(|rest| rest.starts_with('.'))
        };
        if self.written.iter().any(nested) {
            let text = value.to_string();
            return Err(Failure::new(SET_VARIABLE_FAILED, &[&full, &text]));
        }
        ctx.set(&full, value);
        self.written.push(full);
        Ok(())
    }
}
