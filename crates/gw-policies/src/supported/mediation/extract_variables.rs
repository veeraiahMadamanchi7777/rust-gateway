use crate::supported::PolicySupport;

pub const SUPPORT: PolicySupport = PolicySupport {
    kind: "ExtractVariables",
    reads: &[
        "Source",
        "Source@clearPayload",
        "VariablePrefix",
        "URIPath",
        "QueryParam",
        "QueryParam@name",
        "Header",
        "Header@name",
        "FormParam",
        "FormParam@name",
        "Variable",
        "Variable@name",
        "Variable@type",
        "Pattern",
        "Pattern@ignoreCase",
        "JSONPayload",
        "JSONPath",
    ],
};
