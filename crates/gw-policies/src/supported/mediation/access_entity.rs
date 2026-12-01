use crate::supported::PolicySupport;

pub const SUPPORT: PolicySupport = PolicySupport {
    kind: "AccessEntity",
    reads: &[
        "EntityType",
        "EntityType@value",
        "EntityIdentifier",
        "EntityIdentifier@type",
        "EntityIdentifier@ref",
        "SecondaryIdentifier",
        "SecondaryIdentifier@type",
        "SecondaryIdentifier@ref",
        "OutputFormat",
    ],
};
