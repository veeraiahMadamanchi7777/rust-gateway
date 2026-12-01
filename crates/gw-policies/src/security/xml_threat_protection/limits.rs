//! The limits of an XMLThreatProtection policy, read from its
//! configuration. A limit that is absent or negative is not enforced.

use gw_core::ConfigError;
use gw_kit::ElementReader;

/// `None` means no limit (Apigee's default of -1).
pub type Limit = Option<usize>;

/// `<NameLimits>`: characters in a name.
pub struct NameLimits {
    pub element: Limit,
    pub attribute: Limit,
    pub namespace_prefix: Limit,
    pub pi_target: Limit,
}

/// `<StructureLimits>`.
pub struct StructureLimits {
    pub node_depth: Limit,
    pub attribute_count: Limit,
    pub namespace_count: Limit,
    pub child_count: Limit,
    pub counted: Counted,
}

/// Which kinds of child node `<ChildCount>` counts; all by default.
pub struct Counted {
    pub comments: bool,
    pub elements: bool,
    pub processing_instructions: bool,
    pub text: bool,
}

/// `<ValueLimits>`: characters in a value.
pub struct ValueLimits {
    pub text: Limit,
    pub attribute: Limit,
    pub namespace_uri: Limit,
    pub comment: Limit,
    pub pi_data: Limit,
}

pub struct Limits {
    pub names: NameLimits,
    pub structure: StructureLimits,
    pub values: ValueLimits,
}

/// One of the three groups of limits, when the policy has it.
struct Group<'a>(Option<ElementReader<'a>>);

impl Group<'_> {
    fn limit(&self, child: &str) -> Result<Limit, ConfigError> {
        let Some(group) = &self.0 else {
            return Ok(None);
        };
        Ok(group.integer(child)?.and_then(|n| usize::try_from(n).ok()))
    }

    /// An `include...` attribute of `<ChildCount>`, under any of the
    /// given spellings; `true` when absent.
    fn counts(&self, spellings: &[&str]) -> Result<bool, ConfigError> {
        let Some(group) = &self.0 else {
            return Ok(true);
        };
        let child_count = group.child("ChildCount");
        let found = spellings.iter().find_map(|name| {
            let value = child_count.as_ref()?.attr(name)?;
            Some((name, value))
        });
        match found {
            None => Ok(true),
            Some((_, value)) if value.eq_ignore_ascii_case("true") => Ok(true),
            Some((_, value)) if value.eq_ignore_ascii_case("false") => Ok(false),
            Some((name, value)) => {
                let problem = format!("attribute {name} must be true or false, found `{value}`");
                Err(group.error("ChildCount", &problem))
            }
        }
    }
}

fn structure(group: &Group) -> Result<StructureLimits, ConfigError> {
    // The element reference writes includeProcessingInstruction, the
    // attribute table includeProcessingInstructions.
    let pi = [
        "includeProcessingInstruction",
        "includeProcessingInstructions",
    ];
    Ok(StructureLimits {
        node_depth: group.limit("NodeDepth")?,
        attribute_count: group.limit("AttributeCountPerElement")?,
        namespace_count: group.limit("NamespaceCountPerElement")?,
        child_count: group.limit("ChildCount")?,
        counted: Counted {
            comments: group.counts(&["includeComment"])?,
            elements: group.counts(&["includeElement"])?,
            processing_instructions: group.counts(&pi)?,
            text: group.counts(&["includeText"])?,
        },
    })
}

pub fn read(reader: &ElementReader) -> Result<Limits, ConfigError> {
    let names = Group(reader.child("NameLimits"));
    let values = Group(reader.child("ValueLimits"));
    Ok(Limits {
        names: NameLimits {
            element: names.limit("Element")?,
            attribute: names.limit("Attribute")?,
            namespace_prefix: names.limit("NamespacePrefix")?,
            pi_target: names.limit("ProcessingInstructionTarget")?,
        },
        structure: structure(&Group(reader.child("StructureLimits")))?,
        values: ValueLimits {
            text: values.limit("Text")?,
            attribute: values.limit("Attribute")?,
            namespace_uri: values.limit("NamespaceURI")?,
            comment: values.limit("Comment")?,
            pi_data: values.limit("ProcessingInstructionData")?,
        },
    })
}
