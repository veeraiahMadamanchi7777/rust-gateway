use crate::supported::PolicySupport;

pub const SUPPORT: PolicySupport = PolicySupport {
    kind: "XMLThreatProtection",
    reads: &[
        "Source",
        "NameLimits",
        "Element",
        "Attribute",
        "NamespacePrefix",
        "ProcessingInstructionTarget",
        "StructureLimits",
        "NodeDepth",
        "AttributeCountPerElement",
        "NamespaceCountPerElement",
        "ChildCount",
        "ChildCount@includeComment",
        "ChildCount@includeElement",
        "ChildCount@includeProcessingInstruction",
        "ChildCount@includeProcessingInstructions",
        "ChildCount@includeText",
        "ValueLimits",
        "Text",
        "NamespaceURI",
        "Comment",
        "ProcessingInstructionData",
    ],
};
