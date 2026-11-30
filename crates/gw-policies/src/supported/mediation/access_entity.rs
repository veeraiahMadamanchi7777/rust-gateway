use crate::supported::PolicySupport;

pub const SUPPORT: PolicySupport = PolicySupport {
    kind: "AccessEntity",
    reads: &[
        "EntityType",
        "EntityType@value",
        "EntityIdentifier",
        "EntityIdentifier@type",
        "EntityIdentifier@ref",
        "EntityIdentifier@value",
        "SecondaryIdentifier",
        "SecondaryIdentifier@type",
        "SecondaryIdentifier@ref",
        "SecondaryIdentifier@value",
        "OutputFormat",
    ],
};
