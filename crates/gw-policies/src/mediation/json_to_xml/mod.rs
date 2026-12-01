//! JSONToXML: convert a JSON payload to XML.

mod options;
mod writer;

use async_trait::async_trait;
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef};
use gw_kit::{ConversionIo, ElementReader, FaultSpec, IoError};
use options::Options;
use std::sync::Arc;

const EXECUTION_FAILED: FaultSpec = FaultSpec::from_code(
    "steps.jsontoxml.ExecutionFailed",
    500,
    "JSONToXML[{policy}]: Execution failed. reason: {0}",
);
const IN_COMPATIBLE_TYPES: FaultSpec = FaultSpec::from_code(
    "steps.jsontoxml.InCompatibleTypes",
    500,
    "JSONToXML[{policy}]: String can not be assigned to message type.",
);
const INVALID_SOURCE_TYPE: FaultSpec = FaultSpec::from_code(
    "steps.jsontoxml.InvalidSourceType",
    500,
    "JSONToXML[{policy}]: The source type is not valid. Valid source types are [message, string].",
);
const OUTPUT_VARIABLE_IS_NOT_AVAILABLE: FaultSpec = FaultSpec::from_code(
    "steps.jsontoxml.OutputVariableIsNotAvailable",
    500,
    "JSONToXML[{policy}]: Output variable is not available.",
);
const SOURCE_UNAVAILABLE: FaultSpec = FaultSpec::from_code(
    "steps.jsontoxml.SourceUnavailable",
    500,
    "JSONToXML[{policy}]: Source {0} is not available",
);

fn io_fault(error: IoError) -> FaultSpec {
    match error {
        IoError::SourceUnavailable => SOURCE_UNAVAILABLE,
        IoError::InvalidSourceType => INVALID_SOURCE_TYPE,
        IoError::OutputVariableIsNotAvailable => OUTPUT_VARIABLE_IS_NOT_AVAILABLE,
        IoError::InCompatibleTypes => IN_COMPATIBLE_TYPES,
    }
}

pub struct JsonToXml {
    name: String,
    io: ConversionIo,
    options: Options,
}

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    Ok(Arc::new(JsonToXml {
        name: def.name.clone(),
        io: ConversionIo::new(reader.text("Source"), reader.text("OutputVariable")),
        options: Options::parse(reader)?,
    }))
}

impl JsonToXml {
    fn run(&self, ctx: &mut MessageContext) -> Result<(), (FaultSpec, String)> {
        let no_arg = |error| (io_fault(error), self.io.source_name().to_string());
        let input = self.io.read(ctx).map_err(no_arg)?;
        // A message that does not say it is JSON is not converted.
        if input.content_type().is_some_and(|t| !t.contains("json")) {
            return Ok(());
        }
        let json: serde_json::Value =
            serde_json::from_str(&input.text).map_err(|e| (EXECUTION_FAILED, e.to_string()))?;
        let xml = writer::to_xml(&json, &self.options);
        self.io
            .write(ctx, input, xml, "text/xml;charset=UTF-8")
            .map_err(no_arg)
    }
}

#[async_trait]
impl Policy for JsonToXml {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        self.run(ctx)
            .map_err(|(fault, reason)| fault.raise(ctx, &self.name, &[&reason]))
    }
}
