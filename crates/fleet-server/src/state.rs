//! Shared server state: the whole fleet, built once at boot.

use std::sync::Arc;

use agent_memory::{LOCAL, TIKV, TikvMemory};
use agent_runtime::ConversationMemory;
use carrier_tracking_agent::CarrierTracking;
use customs_agent::Customs;
use demand_forecast_agent::DemandForecast;
use exceptions_agent::Exceptions;
use fleet_bus::{AgentHandler, LocalBus};
use fleet_domain::wire::{AgentSummary, FleetStatus};
use fleet_orchestrator::Orchestrator;
use fleet_registry::Registry;
use inventory_agent::Inventory;
use procurement_agent::Procurement;
use rig_memory::MemoryStore;
use routing_agent::Routing;

use crate::settings::Settings;

/// Everything a request handler needs.
pub struct Inner {
    /// The supervisor, over the in-process bus.
    pub orchestrator: Orchestrator<LocalBus>,
    /// The agents, for the roster.
    pub bus: LocalBus,
    /// The deployment's environment label.
    pub environment: String,
    /// Memory backend name.
    pub memory: &'static str,
}

/// Cheaply cloneable handle to [`Inner`].
#[derive(Clone)]
pub struct AppState(Arc<Inner>);

impl std::ops::Deref for AppState {
    type Target = Inner;

    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl AppState {
    /// Boot every agent, put it on the bus, and register its card. One bad
    /// card or skill file stops the whole fleet with the agent named.
    pub async fn boot(settings: &Settings) -> anyhow::Result<Self> {
        let tikv = if settings.tikv_pd_endpoints.is_empty() {
            tracing::warn!("TIKV_PD_ENDPOINTS is unset: memory is in-process and will not persist");
            None
        } else {
            Some(TikvMemory::connect(settings.tikv_pd_endpoints.clone()).await?)
        };
        // One store for the fleet; each agent's conversations are kept
        // apart by its name.
        let local = MemoryStore::default();
        let memory = || match &tikv {
            Some(tikv) => ConversationMemory::Tikv(tikv.conversations()),
            None => ConversationMemory::Local(local.clone()),
        };

        let agents: Vec<Arc<dyn AgentHandler>> = vec![
            Arc::new(DemandForecast::boot(memory())?),
            Arc::new(Inventory::boot(memory())?),
            Arc::new(Procurement::boot(memory())?),
            Arc::new(Routing::boot(memory())?),
            Arc::new(CarrierTracking::boot(memory())?),
            Arc::new(Customs::boot(memory())?),
            Arc::new(Exceptions::boot(memory())?),
        ];

        let mut bus = LocalBus::new();
        let mut registry = Registry::new();
        for agent in agents {
            registry.register(agent.core().spec().clone())?;
            bus.attach(agent);
        }
        for capability in registry.missing() {
            tracing::warn!(%capability, "no agent has this capability");
        }
        tracing::info!(agents = bus.agents().count(), "fleet assembled");

        Ok(Self(Arc::new(Inner {
            orchestrator: Orchestrator::new(Arc::new(registry), bus.clone()),
            bus,
            environment: settings.environment.clone(),
            memory: if tikv.is_some() { TIKV } else { LOCAL },
        })))
    }

    /// The roster page's data.
    pub fn fleet(&self) -> FleetStatus {
        let registry = self.orchestrator.registry();
        let mut provider = String::new();
        let mut model = String::new();
        let agents = self
            .bus
            .agents()
            .map(|agent| {
                let core = agent.core();
                let spec = core.spec();
                provider = core.mind().provider().as_str().to_owned();
                model = core.mind().model().to_owned();
                AgentSummary {
                    id: spec.id.to_string(),
                    name: spec.card.name.clone(),
                    description: spec.card.description.clone(),
                    capability: spec.capability,
                    skills: spec
                        .skills
                        .iter()
                        .map(|skill| skill.title().to_owned())
                        .collect(),
                    tools: core.mind().tools().to_vec(),
                    requires_approval: spec
                        .skills
                        .iter()
                        .any(|skill| skill.limits().requires_approval),
                    healthy: registry.is_healthy(&spec.id),
                }
            })
            .collect();
        FleetStatus {
            environment: self.environment.clone(),
            provider,
            model,
            memory: self.memory.to_owned(),
            agents,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fleet_domain::{Capability, FleetEvent, Sku, TaskState};
    use std::path::PathBuf;

    fn settings() -> Settings {
        Settings {
            bind: "127.0.0.1:0".to_owned(),
            environment: "non-prod".to_owned(),
            frontend_dist: PathBuf::from("dist"),
            tikv_pd_endpoints: Vec::new(),
        }
    }

    #[tokio::test]
    async fn the_whole_fleet_boots_and_covers_every_capability()
    -> Result<(), Box<dyn std::error::Error>> {
        let state = AppState::boot(&settings()).await?;
        let fleet = state.fleet();
        assert_eq!(fleet.agents.len(), Capability::ALL.len());
        assert!(state.orchestrator.registry().missing().is_empty());
        assert!(fleet.agents.iter().all(|agent| !agent.tools.is_empty()));
        Ok(())
    }

    #[tokio::test]
    async fn low_stock_runs_through_the_real_agents_to_the_approval_gate()
    -> Result<(), Box<dyn std::error::Error>> {
        let state = AppState::boot(&settings()).await?;
        let root = state
            .orchestrator
            .on_event(FleetEvent::StockLow {
                sku: Sku::parse("PUMP-204")?,
                on_hand: 3,
            })
            .await;
        let path: Vec<(Capability, TaskState)> = state
            .orchestrator
            .tree(root)
            .iter()
            .map(|task| (task.capability, task.state))
            .collect();
        assert_eq!(
            path,
            vec![
                (Capability::Inventory, TaskState::Delegated),
                (Capability::Procurement, TaskState::AwaitingApproval),
            ]
        );
        Ok(())
    }
}
