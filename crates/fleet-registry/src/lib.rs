//! The registry: which agent has which capability.
//!
//! The orchestrator never names an agent. It asks the registry "who can do
//! this?" and gets an agent id back, so an agent can be replaced without the
//! orchestrator changing.

use std::collections::BTreeMap;
use std::sync::{Mutex, PoisonError};

use agent_core::{AgentCard, AgentId};
use fleet_bus::AgentSpec;
use fleet_domain::Capability;
use thiserror::Error;

/// Registering an agent failed.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum RegistryError {
    /// Two agents claim the same capability.
    #[error("capability `{capability}` is claimed by both `{first}` and `{second}`")]
    DuplicateCapability {
        /// The capability.
        capability: Capability,
        /// The agent already registered.
        first: String,
        /// The agent that tried to register.
        second: String,
    },
}

/// Every registered agent, by capability.
#[derive(Debug, Default)]
pub struct Registry {
    by_capability: BTreeMap<Capability, AgentSpec>,
    // A plain mutex: held for a few instructions, never across an await.
    unhealthy: Mutex<Vec<AgentId>>,
}

impl Registry {
    /// An empty registry.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Register an agent. One agent per capability.
    pub fn register(&mut self, spec: AgentSpec) -> Result<(), RegistryError> {
        if let Some(existing) = self.by_capability.get(&spec.capability) {
            return Err(RegistryError::DuplicateCapability {
                capability: spec.capability,
                first: existing.id.to_string(),
                second: spec.id.to_string(),
            });
        }
        self.by_capability.insert(spec.capability, spec);
        Ok(())
    }

    /// The agent that has `capability`.
    #[must_use]
    pub fn who_can(&self, capability: Capability) -> Option<&AgentSpec> {
        self.by_capability.get(&capability)
    }

    /// The card of the agent named `id`.
    #[must_use]
    pub fn card(&self, id: &str) -> Option<&AgentCard> {
        self.by_capability
            .values()
            .find(|spec| spec.id.as_str() == id)
            .map(|spec| &spec.card)
    }

    /// Every registered agent, in capability order.
    pub fn agents(&self) -> impl Iterator<Item = &AgentSpec> {
        self.by_capability.values()
    }

    /// Capabilities nobody has registered for.
    #[must_use]
    pub fn missing(&self) -> Vec<Capability> {
        Capability::ALL
            .into_iter()
            .filter(|capability| !self.by_capability.contains_key(capability))
            .collect()
    }

    /// Record whether an agent is answering.
    pub fn set_healthy(&self, id: &AgentId, healthy: bool) {
        let mut unhealthy = self
            .unhealthy
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        unhealthy.retain(|agent| agent != id);
        if !healthy {
            unhealthy.push(id.clone());
        }
    }

    /// True unless the agent was marked as not answering.
    #[must_use]
    pub fn is_healthy(&self, id: &AgentId) -> bool {
        let unhealthy = self
            .unhealthy
            .lock()
            .unwrap_or_else(PoisonError::into_inner);
        !unhealthy.contains(id)
    }
}
