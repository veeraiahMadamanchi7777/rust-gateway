//! OASValidation: validates a request or a response against an OpenAPI 3.0
//! specification stored in the bundle under `resources/oas`. The
//! specification is parsed and checked when the proxy is deployed.

// Removed once the checks that read these land.
#![allow(dead_code)]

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
use subject::Subject;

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
        let Some(spec) = spec else {
            let reason = format!("The OpenAPI Specification '{url}' does not exist");
            return Err(Failure::Invalid {
                reason,
                response: subject.response,
            });
        };
        self.validate(&spec, &subject)
    }

    fn validate(&self, _spec: &Spec, _subject: &Subject) -> Result<(), Failure> {
        let _ = &self.options;
        Ok(())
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
