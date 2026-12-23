//! The inventory agent.
//!
//! Knows stock levels and protects stock cover.
//!
//! This crate holds only what is unique to the agent: its card
//! (`agent-card.toml`), its skills (`skills/`), the services it calls
//! (`tools/`), and how it answers a task. Everything else is the chassis.

pub mod tools;

use agent_runtime::ConversationMemory;
use fleet_bus::{AgentCore, AgentHandler, BootError};
use fleet_domain::{Capability, FleetEvent, TaskOutcome, TaskRequest};
use futures::future::BoxFuture;

/// The capability this agent has; its name is the agent's id.
pub const CAPABILITY: Capability = Capability::Inventory;

const CARD: &str = include_str!("../agent-card.toml");
const SKILLS: &[(&str, &str)] = &[(
    "stock-check.toml",
    include_str!("../skills/stock-check.toml"),
)];

/// The inventory agent.
pub struct Inventory {
    core: AgentCore,
}

impl Inventory {
    /// Validate the card and skills and assemble the agent.
    pub fn boot(memory: ConversationMemory) -> Result<Self, BootError> {
        Ok(Self {
            core: AgentCore::boot(CAPABILITY, CARD, SKILLS, tools::services(), memory)?,
        })
    }
}

/// The answer for work this agent recognises but does not perform yet.
fn deferred(work: &str) -> TaskOutcome {
    TaskOutcome::Deferred {
        reason: format!("{work} is not implemented in this iteration"),
    }
}

impl AgentHandler for Inventory {
    fn core(&self) -> &AgentCore {
        &self.core
    }

    /// Iteration 1 answers with the *shape* of the agent's decision: whom it
    /// brings in, or that it needs approval. The work itself, which calls
    /// the model through `self.core.mind()`, is added next.
    fn handle(&self, task: TaskRequest) -> BoxFuture<'_, TaskOutcome> {
        let outcome = match task.event {
            FleetEvent::StockLow { .. } | FleetEvent::DemandSpike { .. } => {
                TaskOutcome::Delegated {
                    to: vec![Capability::Procurement],
                }
            }
            _ => deferred("the stock-cover check"),
        };
        Box::pin(async move { outcome })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use fleet_bus::AgentSpec;

    #[test]
    fn card_and_skills_are_valid() -> Result<(), BootError> {
        let spec = AgentSpec::compile(CAPABILITY, CARD, SKILLS)?;
        assert_eq!(spec.id.as_str(), "inventory");
        assert_eq!(spec.card.skills.len(), SKILLS.len());
        Ok(())
    }
}
