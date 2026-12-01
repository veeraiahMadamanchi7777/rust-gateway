//! Extension policies, built from their XML and run at the policy boundary.
//! Expected values come from the Apigee policy reference pages.

mod medext_support;

#[path = "extension/assert_condition.rs"]
mod assert_condition;
#[path = "extension/flow_callout.rs"]
mod flow_callout;
#[cfg(feature = "javascript")]
#[path = "extension/javascript.rs"]
mod javascript;
#[cfg(feature = "javascript")]
#[path = "extension/javascript_engine.rs"]
mod javascript_engine;
#[path = "extension/message_logging.rs"]
mod message_logging;
#[path = "extension/message_logging_buffer.rs"]
mod message_logging_buffer;
#[path = "extension/service_callout.rs"]
mod service_callout;
#[path = "extension/service_callout_balancer.rs"]
mod service_callout_balancer;
#[path = "extension/service_callout_faults.rs"]
mod service_callout_faults;
