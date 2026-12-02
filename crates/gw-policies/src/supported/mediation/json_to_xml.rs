use crate::supported::PolicySupport;

pub const SUPPORT: PolicySupport = PolicySupport {
    kind: "JSONToXML",
    reads: &[
        "Source",
        "OutputVariable",
        "Options",
        "Options/OmitXmlDeclaration",
        "Options/Indent",
        "Options/ObjectRootElementName",
        "Options/ArrayRootElementName",
        "Options/ArrayItemElementName",
        "Options/AttributeBlockName",
        "Options/AttributePrefix",
        "Options/NamespaceBlockName",
        "Options/DefaultNamespaceNodeName",
        "Options/NamespaceSeparator",
        "Options/TextNodeName",
        "Options/NullValue",
        "Options/InvalidCharsReplacement",
    ],
};
