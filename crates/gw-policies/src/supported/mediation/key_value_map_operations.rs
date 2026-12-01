use crate::supported::PolicySupport;

pub const SUPPORT: PolicySupport = PolicySupport {
    kind: "KeyValueMapOperations",
    reads: &[
        "@mapIdentifier",
        "MapName",
        "MapName@ref",
        "MapName@value",
        "Scope",
        "ExpiryTimeInSecs",
        "InitialEntries",
        "Entry",
        "Get",
        "Get@assignTo",
        "Get@index",
        "Put",
        "Put@override",
        "Delete",
        "Key",
        "Parameter",
        "Parameter@ref",
        "Parameter@value",
        "Value",
        "Value@ref",
        "Value@value",
    ],
};
