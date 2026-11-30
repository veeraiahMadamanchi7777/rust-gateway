use crate::supported::PolicySupport;

pub const SUPPORT: PolicySupport = PolicySupport {
    kind: "RegularExpressionProtection",
    reads: &[
        "Source",
        "IgnoreUnresolvedVariables",
        "URIPath",
        "QueryParam",
        "QueryParam@name",
        "Header",
        "Header@name",
        "FormParam",
        "FormParam@name",
        "Variable",
        "Variable@name",
        "JSONPayload",
        "JSONPath",
        "Expression",
        "Pattern",
    ],
};
