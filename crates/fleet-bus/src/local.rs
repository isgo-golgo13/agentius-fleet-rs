//! The in-process bus.

use std::collections::BTreeMap;
use std::sync::Arc;

use agent_core::AgentId;
use fleet_domain::{TaskOutcome, TaskRequest};

use crate::{AgentHandler, Bus, BusError};

/// Calls agents that live in the same process. This is what the all-in-one
/// `fleet` binary uses, and what tests use.
#[derive(Clone, Default)]
pub struct LocalBus {
    agents: BTreeMap<AgentId, Arc<dyn AgentHandler>>,
}

impl LocalBus {
    /// A bus with no agents.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Put an agent on the bus under its own id. A second agent with the
    /// same id replaces the first.
    pub fn attach(&mut self, agent: Arc<dyn AgentHandler>) {
        let id = agent.core().spec().id.clone();
        self.agents.insert(id, agent);
    }

    /// Every agent on the bus, in id order.
    pub fn agents(&self) -> impl Iterator<Item = &Arc<dyn AgentHandler>> {
        self.agents.values()
    }
}

impl Bus for LocalBus {
    async fn dispatch(&self, agent: &AgentId, task: TaskRequest) -> Result<TaskOutcome, BusError> {
        let handler = self
            .agents
            .get(agent)
            .ok_or_else(|| BusError::UnknownAgent(agent.to_string()))?;
        Ok(handler.handle(task).await)
    }
}
