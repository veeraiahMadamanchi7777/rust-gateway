//! One call registers every policy of every category.

use gw_core::PolicyRegistry;

#[test]
fn register_all_registers_every_category() {
    let mut registry = PolicyRegistry::default();
    gw_policies::register_all(&mut registry);
    let kinds = [
        "Quota",
        "SpikeArrest",
        "ResponseCache",
        "VerifyAPIKey",
        "OAuthV2",
        "CORS",
        "AssignMessage",
        "ExtractVariables",
        "KeyValueMapOperations",
        "RaiseFault",
        "ServiceCallout",
        "FlowCallout",
        "MessageLogging",
    ];
    for kind in kinds {
        assert!(registry.supports(kind), "{kind} is registered");
    }
}
