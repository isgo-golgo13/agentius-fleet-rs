//! The external systems this agent calls.

use agent_tools::ServiceEndpoint;

/// This agent calls no external service: it works from the event itself and
/// the clock, then brings in other agents.
#[must_use]
pub fn services() -> Vec<ServiceEndpoint> {
    Vec::new()
}
