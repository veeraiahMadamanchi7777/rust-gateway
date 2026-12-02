use crate::supported::PolicySupport;

pub const SUPPORT: PolicySupport = PolicySupport {
    kind: "XMLThreatProtection",
    reads: &[
        "Source",
        "NameLimits",
        "NameLimits/Element",
        "NameLimits/Attribute",
        "NameLimits/NamespacePrefix",
        "NameLimits/ProcessingInstructionTarget",
        "StructureLimits",
        "StructureLimits/NodeDepth",
        "StructureLimits/AttributeCountPerElement",
        "StructureLimits/NamespaceCountPerElement",
        "StructureLimits/ChildCount",
        "StructureLimits/ChildCount@includeComment",
        "StructureLimits/ChildCount@includeElement",
        "StructureLimits/ChildCount@includeProcessingInstruction",
        "StructureLimits/ChildCount@includeProcessingInstructions",
        "StructureLimits/ChildCount@includeText",
        "ValueLimits",
        "ValueLimits/Text",
        "ValueLimits/Attribute",
        "ValueLimits/NamespaceURI",
        "ValueLimits/Comment",
        "ValueLimits/ProcessingInstructionData",
    ],
};
