//! The external systems this agent calls.

use std::env;

use agent_tools::ServiceEndpoint;

/// The service this agent's skills call through `service_call`. Its address
/// comes from `CUSTOMS_BROKER_ADDRESS`; the default is the in-cluster name.
#[must_use]
pub fn services() -> Vec<ServiceEndpoint> {
    let address = env::var("CUSTOMS_BROKER_ADDRESS")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "quic://customs-broker.internal:7443".to_owned());
    vec![ServiceEndpoint {
        name: "customs-broker".to_owned(),
        address,
    }]
}
