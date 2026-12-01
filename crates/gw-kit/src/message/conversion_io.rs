use crate::MessageRef;
use gw_core::{Message, MessageContext, Value, Variables};

/// Why a format conversion could not read its source or store its output.
/// The names are the fault names Apigee's conversion policies share.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IoError {
    SourceUnavailable,
    InvalidSourceType,
    OutputVariableIsNotAvailable,
    InCompatibleTypes,
}

/// The `<Source>` and `<OutputVariable>` of a policy that converts a
/// payload from one format to another (JSONToXML, XMLToJSON). The source
/// is a message or a string variable; the output must be of the same kind.
pub struct ConversionIo {
    source: MessageRef,
    output: Option<String>,
}

/// The text to convert and where it came from.
pub struct Input {
    pub text: String,
    /// The source message, when the source is a message.
    message: Option<Message>,
}

impl Input {
    /// The source message's content type, lower-cased; `None` for a string.
    pub fn content_type(&self) -> Option<String> {
        let message = self.message.as_ref()?;
        Some(
            message
                .headers
                .get("Content-Type")
                .unwrap_or("")
                .to_lowercase(),
        )
    }
}

impl ConversionIo {
    pub fn new(source: Option<&str>, output: Option<&str>) -> Self {
        ConversionIo {
            source: MessageRef::parse_or_message(source),
            output: output.map(str::to_string),
        }
    }

    /// The source as the policy names it (`message` when it names none).
    pub fn source_name(&self) -> &str {
        self.source.name()
    }

    pub fn read(&self, ctx: &MessageContext) -> Result<Input, IoError> {
        if let Some(message) = self.source.get(ctx) {
            return Ok(Input {
                text: message.content(),
                message: Some(message.clone()),
            });
        }
        let named = matches!(self.source, MessageRef::Named(_));
        match ctx.get(self.source.name()).filter(|_| named) {
            Some(Value::Str(_)) if self.output.is_none() => {
                Err(IoError::OutputVariableIsNotAvailable)
            }
            Some(Value::Str(text)) => Ok(Input {
                text,
                message: None,
            }),
            Some(_) => Err(IoError::InvalidSourceType),
            None => Err(IoError::SourceUnavailable),
        }
    }

    /// Store the converted text: in the output message with the given
    /// content type, or in the output variable for a string source.
    pub fn write(
        &self,
        ctx: &mut MessageContext,
        input: Input,
        text: String,
        content_type: &str,
    ) -> Result<(), IoError> {
        let output = self.output.as_deref();
        let target = output.map_or(self.source.clone(), MessageRef::parse);
        let is_message = target.get(ctx).is_some();
        let is_variable = !is_message && ctx.get(target.name()).is_some();
        match input.message {
            Some(_) if is_variable => Err(IoError::InCompatibleTypes),
            None if is_message => Err(IoError::InCompatibleTypes),
            None => {
                ctx.set(target.name(), text);
                Ok(())
            }
            Some(source) => {
                if !is_message {
                    target.put(ctx, source);
                }
                if let Some(message) = target.get_mut(ctx) {
                    message.body = text.into_bytes();
                    message.headers.set("Content-Type", content_type);
                }
                Ok(())
            }
        }
    }
}
