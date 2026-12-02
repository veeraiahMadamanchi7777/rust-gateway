//! OASValidation: validates a request or a response against an OpenAPI 3.0
//! specification stored in the bundle under `resources/oas`. The
//! specification is parsed and checked when the proxy is deployed.

// Removed once the checks that read these land.
#![allow(dead_code)]

mod check;
mod config;
mod faults;
mod spec;
mod subject;

use async_trait::async_trait;
use config::{Options, Resource};
use faults::Failure;
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef};
use gw_kit::ElementReader;
use spec::Spec;
use std::sync::Arc;

struct OasValidation {
    name: String,
    source: String,
    resource: Resource,
    options: Options,
}

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    Ok(Arc::new(OasValidation {
        name: def.name.clone(),
        source: reader
            .text("Source")
            .unwrap_or("request")
            .trim()
            .to_string(),
        resource: config::resource(def, &reader)?,
        options: config::options(&reader)?,
    }))
}

impl OasValidation {
    fn check(
        &self,
        ctx: &MessageContext,
        url: &str,
        spec: Option<Arc<Spec>>,
    ) -> Result<(), Failure> {
        let subject = subject::subject(ctx, &self.source)?;
        let outcome = match spec {
            Some(spec) => check::validate(&spec, &subject, &self.options),
            None => Err(format!("The OpenAPI Specification '{url}' does not exist")),
        };
        outcome.map_err(|reason| Failure::Invalid {
            reason,
            response: subject.response,
        })
    }
}

#[async_trait]
impl Policy for OasValidation {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        let (url, spec) = self.resource.select(ctx);
        let outcome = self.check(ctx, &url, spec);
        outcome.map_err(|failure| faults::raise(ctx, &self.name, &url, &self.source, failure))
    }
}
