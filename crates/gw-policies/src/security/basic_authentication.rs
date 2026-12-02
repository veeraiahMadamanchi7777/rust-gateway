//! BasicAuthentication: encodes a user name and password into a
//! `Basic <base64>` value, or decodes such a value into two variables.

use async_trait::async_trait;
use base64::engine::general_purpose::STANDARD;
use base64::Engine;
use gw_core::Value;
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef, Variables};
use gw_kit::{set_variable, strip_scheme, variable_text, ElementReader, MessageReach};
use std::sync::Arc;

gw_kit::fault_catalog! { "steps.basicauthentication" =>
    INVALID_SOURCE: InvalidBasicAuthenticationSource, 500, "Source variable : {0} for basic authentication decode policy is not valid";
    UNRESOLVED_VARIABLE: UnresolvedVariable, 500, "Unresolved variable : {0}";
}

const FAMILY: &str = "BasicAuthentication";

enum Operation {
    Encode { assign_to: String, create_new: bool },
    Decode { source: String },
}

struct BasicAuthentication {
    name: String,
    operation: Operation,
    ignore_unresolved: bool,
    user: String,
    password: String,
}

fn operation(reader: &ElementReader) -> Result<Operation, ConfigError> {
    let required = |child: &str, error: &str| {
        let problem = format!("is required ({error})");
        reader
            .text(child)
            .ok_or_else(|| reader.error(child, &problem))
    };
    match reader.required("Operation")? {
        "Encode" => Ok(Operation::Encode {
            assign_to: required("AssignTo", "AssignToRequired")?.to_string(),
            create_new: reader
                .child("AssignTo")
                .is_some_and(|a| a.element().bool_attr("createNew", false)),
        }),
        "Decode" => Ok(Operation::Decode {
            source: required("Source", "SourceRequired")?.to_string(),
        }),
        other => Err(reader.error(
            "Operation",
            &format!("must be Encode or Decode, found `{other}`"),
        )),
    }
}

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    let reference = |child: &str, error: &str| {
        let found = reader
            .child(child)
            .and_then(|c| c.attr("ref"))
            .filter(|r| !r.is_empty());
        found
            .map(str::to_string)
            .ok_or_else(|| reader.error(child, &format!("is required ({error})")))
    };
    Ok(Arc::new(BasicAuthentication {
        name: def.name.clone(),
        user: reference("User", "UserNameRequired")?,
        password: reference("Password", "PasswordRequired")?,
        operation: operation(&reader)?,
        ignore_unresolved: reader.bool("IgnoreUnresolvedVariables", true)?,
    }))
}

impl BasicAuthentication {
    /// A variable's text; unresolved is empty when that is ignored.
    fn read(&self, ctx: &mut MessageContext, name: &str) -> Result<Option<String>, Fault> {
        match variable_text(ctx, name) {
            None if !self.ignore_unresolved => {
                Err(UNRESOLVED_VARIABLE.fail(ctx, FAMILY, &self.name, &[name]))
            }
            found => Ok(found),
        }
    }

    fn encode(
        &self,
        ctx: &mut MessageContext,
        assign_to: &str,
        create_new: bool,
    ) -> Result<(), Fault> {
        let user = self.read(ctx, &self.user)?.unwrap_or_default();
        let password = self.read(ctx, &self.password)?.unwrap_or_default();
        if create_new || ctx.get(assign_to).is_none() {
            let encoded = STANDARD.encode(format!("{user}:{password}"));
            let value = Value::from(format!("Basic {encoded}"));
            // A read-only variable is left as it is: the page names no
            // fault for it.
            set_variable(ctx, assign_to, value, MessageReach::FlowMessages);
        }
        Ok(())
    }

    fn decode(&self, ctx: &mut MessageContext, source: &str) -> Result<(), Fault> {
        let Some(value) = self.read(ctx, source)? else {
            return Ok(());
        };
        let decoded = strip_scheme(&value, "Basic")
            .and_then(|encoded| STANDARD.decode(encoded).ok())
            .and_then(|bytes| String::from_utf8(bytes).ok());
        let pair = decoded.as_deref().and_then(|text| text.split_once(':'));
        let Some((user, password)) = pair else {
            return Err(INVALID_SOURCE.fail(ctx, FAMILY, &self.name, &[source]));
        };
        // A read-only variable is left as it is: the page names no fault.
        let flow = MessageReach::FlowMessages;
        set_variable(ctx, &self.user, user.into(), flow);
        set_variable(ctx, &self.password, password.into(), flow);
        Ok(())
    }
}

#[async_trait]
impl Policy for BasicAuthentication {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        match &self.operation {
            Operation::Encode {
                assign_to,
                create_new,
            } => self.encode(ctx, assign_to, *create_new),
            Operation::Decode { source } => self.decode(ctx, source),
        }
    }
}
