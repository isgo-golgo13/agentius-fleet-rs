//! The external systems this agent calls.

use std::env;

use agent_tools::ServiceEndpoint;

/// The service this agent's skills call through `service_call`. Its address
/// comes from `CARRIER_API_ADDRESS`; the default is the in-cluster name.
#[must_use]
pub fn services() -> Vec<ServiceEndpoint> {
    let address = env::var("CARRIER_API_ADDRESS")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "quic://carrier-api.internal:7443".to_owned());
    vec![ServiceEndpoint {
        name: "carrier-api".to_owned(),
        address,
    }]
}
