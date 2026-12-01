use crate::supported::PolicySupport;

pub const SUPPORT: PolicySupport = PolicySupport {
    kind: "JSONToXML",
    reads: &[
        "Source",
        "OutputVariable",
        "Options",
        "OmitXmlDeclaration",
        "Indent",
        "ObjectRootElementName",
        "ArrayRootElementName",
        "ArrayItemElementName",
        "AttributeBlockName",
        "AttributePrefix",
        "NamespaceBlockName",
        "DefaultNamespaceNodeName",
        "NamespaceSeparator",
        "TextNodeName",
        "NullValue",
        "InvalidCharsReplacement",
    ],
};
