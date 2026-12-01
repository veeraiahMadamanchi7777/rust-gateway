use crate::supported::PolicySupport;

pub const SUPPORT: PolicySupport = PolicySupport {
    kind: "XMLToJSON",
    reads: &[
        "Source",
        "OutputVariable",
        "Format",
        "Options",
        "RecognizeNumber",
        "RecognizeBoolean",
        "RecognizeNull",
        "NullValue",
        "NamespaceBlockName",
        "DefaultNamespaceNodeName",
        "NamespaceSeparator",
        "TextAlwaysAsProperty",
        "TextNodeName",
        "AttributeBlockName",
        "AttributePrefix",
        "OutputPrefix",
        "OutputSuffix",
        "StripLevels",
        "TreatAsArray",
        "Path",
        "Path@unwrap",
    ],
};
