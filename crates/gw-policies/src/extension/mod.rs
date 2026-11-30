//! Extension policies: they call out of the flow, to services, shared
//! flows, logs and scripts.

pub mod assert_condition;
pub mod flow_callout;
#[cfg(feature = "javascript")]
pub mod javascript;
pub mod message_logging;
pub mod service_callout;

use gw_core::PolicyRegistry;

pub fn register(registry: &mut PolicyRegistry) {
    registry.register("AssertCondition", assert_condition::factory);
    registry.register("FlowCallout", flow_callout::factory);
    #[cfg(feature = "javascript")]
    registry.register("Javascript", javascript::factory);
    registry.register("MessageLogging", message_logging::factory);
    registry.register("ServiceCallout", service_callout::factory);
}
