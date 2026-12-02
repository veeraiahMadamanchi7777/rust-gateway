use crate::supported::PolicySupport;

pub const SUPPORT: PolicySupport = PolicySupport {
    kind: "XMLToJSON",
    reads: &[
        "Source",
        "OutputVariable",
        "Format",
        "Options",
        "Options/RecognizeNumber",
        "Options/RecognizeBoolean",
        "Options/RecognizeNull",
        "Options/NullValue",
        "Options/NamespaceBlockName",
        "Options/DefaultNamespaceNodeName",
        "Options/NamespaceSeparator",
        "Options/TextAlwaysAsProperty",
        "Options/TextNodeName",
        "Options/AttributeBlockName",
        "Options/AttributePrefix",
        "Options/OutputPrefix",
        "Options/OutputSuffix",
        "Options/StripLevels",
        "Options/TreatAsArray",
        "Options/TreatAsArray/Path",
        "Options/TreatAsArray/Path@unwrap",
    ],
};
