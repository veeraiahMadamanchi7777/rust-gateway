use super::faults::{Failure, UNABLE_TO_CAST};
use gw_core::Value;

/// The `type` attribute of a `<Variable>` under a payload element.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VarType {
    String,
    Boolean,
    Integer,
    Long,
    Float,
    Double,
    Nodeset,
}

impl VarType {
    /// The type an attribute names, in any case; `None` when Apigee has
    /// no such type.
    pub fn parse(text: &str) -> Option<VarType> {
        Some(match text.trim().to_lowercase().as_str() {
            "string" => VarType::String,
            "boolean" => VarType::Boolean,
            "integer" => VarType::Integer,
            "long" => VarType::Long,
            "float" => VarType::Float,
            "double" => VarType::Double,
            "nodeset" => VarType::Nodeset,
            _ => return None,
        })
    }

    pub fn name(self) -> &'static str {
        match self {
            VarType::String => "string",
            VarType::Boolean => "boolean",
            VarType::Integer => "integer",
            VarType::Long => "long",
            VarType::Float => "float",
            VarType::Double => "double",
            VarType::Nodeset => "nodeset",
        }
    }

    pub fn unable_to_cast(self, text: &str) -> Failure {
        Failure::new(UNABLE_TO_CAST, &[text, self.name()])
    }

    /// Read text as a value of this type.
    pub fn cast_text(self, text: &str) -> Result<Value, Failure> {
        let trimmed = text.trim();
        let value = match self {
            VarType::Integer | VarType::Long => trimmed.parse().ok().map(Value::Int),
            VarType::Float | VarType::Double => trimmed.parse().ok().map(Value::Float),
            VarType::Boolean => trimmed.parse().ok().map(Value::Bool),
            VarType::String | VarType::Nodeset => Some(Value::Str(text.to_string())),
        };
        value.ok_or_else(|| self.unable_to_cast(text))
    }

    /// A number as a value of this type; `text` is what it was read from.
    pub fn cast_number(self, number: f64, text: &str) -> Result<Value, Failure> {
        if !number.is_finite() {
            return Err(self.unable_to_cast(text));
        }
        Ok(match self {
            VarType::Integer | VarType::Long => Value::Int(number.trunc() as i64),
            _ => Value::Float(number),
        })
    }
}
