//! The external systems this agent calls.

use std::env;

use agent_tools::ServiceEndpoint;

/// The service this agent's skills call through `service_call`. Its address
/// comes from `WMS_ADDRESS`; the default is the in-cluster name.
#[must_use]
pub fn services() -> Vec<ServiceEndpoint> {
    let address = env::var("WMS_ADDRESS")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .unwrap_or_else(|| "quic://wms.internal:7443".to_owned());
    vec![ServiceEndpoint {
        name: "wms".to_owned(),
        address,
    }]
}
