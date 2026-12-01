//! XMLToJSON: convert an XML payload to JSON.

mod convert;
mod options;

use async_trait::async_trait;
use gw_core::{ConfigError, Fault, MessageContext, Policy, PolicyDef};
use gw_kit::{ConversionIo, ElementReader, FaultDef, IoError};
use options::Options;
use std::sync::Arc;

const EXECUTION_FAILED: FaultDef = FaultDef::new(
    "steps.xmltojson.ExecutionFailed",
    500,
    "XMLToJSON[{policy}]: Execution failed. reason: {0}",
);
const IN_COMPATIBLE_TYPES: FaultDef = FaultDef::new(
    "steps.xmltojson.InCompatibleTypes",
    500,
    "XMLToJSON[{policy}]: String can not be assigned to message type.",
);
const INVALID_SOURCE_TYPE: FaultDef = FaultDef::new(
    "steps.xmltojson.InvalidSourceType",
    500,
    "XMLToJSON[{policy}]: The source type is not valid. Valid source types are [message, string].",
);
const OUTPUT_VARIABLE_IS_NOT_AVAILABLE: FaultDef = FaultDef::new(
    "steps.xmltojson.OutputVariableIsNotAvailable",
    500,
    "XMLToJSON[{policy}]: Output variable is not available.",
);
const SOURCE_UNAVAILABLE: FaultDef = FaultDef::new(
    "steps.xmltojson.SourceUnavailable",
    500,
    "XMLToJSON[{policy}]: Source {0} is not available",
);

fn io_fault(error: IoError) -> FaultDef {
    match error {
        IoError::SourceUnavailable => SOURCE_UNAVAILABLE,
        IoError::InvalidSourceType => INVALID_SOURCE_TYPE,
        IoError::OutputVariableIsNotAvailable => OUTPUT_VARIABLE_IS_NOT_AVAILABLE,
        IoError::InCompatibleTypes => IN_COMPATIBLE_TYPES,
    }
}

pub struct XmlToJson {
    name: String,
    io: ConversionIo,
    options: Options,
}

pub fn factory(def: &PolicyDef) -> Result<Arc<dyn Policy>, ConfigError> {
    let reader = ElementReader::new(&def.name, &def.config);
    Ok(Arc::new(XmlToJson {
        name: def.name.clone(),
        io: ConversionIo::new(reader.text("Source"), reader.text("OutputVariable")),
        options: Options::parse(reader)?,
    }))
}

impl XmlToJson {
    fn run(&self, ctx: &mut MessageContext) -> Result<(), (FaultDef, String)> {
        let no_arg = |error| (io_fault(error), self.io.source_name().to_string());
        let input = self.io.read(ctx).map_err(no_arg)?;
        // A message that does not say it is XML is not converted.
        if input.content_type().is_some_and(|t| !t.contains("xml")) {
            return Ok(());
        }
        let json = convert::to_json(&input.text, &self.options)
            .map_err(|reason| (EXECUTION_FAILED, reason))?;
        self.io
            .write(ctx, input, json, "application/json")
            .map_err(no_arg)
    }
}

#[async_trait]
impl Policy for XmlToJson {
    async fn execute(&self, ctx: &mut MessageContext) -> Result<(), Fault> {
        self.run(ctx)
            .map_err(|(fault, reason)| fault.raise(ctx, &self.name, &[&reason]))
    }
}
