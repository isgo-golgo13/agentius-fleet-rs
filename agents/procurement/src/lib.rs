//! The procurement agent.
//!
//! Raises purchase orders. Every order waits for human approval.
//!
//! This crate holds only what is unique to the agent: its card
//! (`agent-card.toml`), its skills (`skills/`), the services it calls
//! (`tools/`), and how it answers a task. Everything else is the chassis.

pub mod tools;

use agent_runtime::ConversationMemory;
use fleet_bus::{AgentCore, AgentHandler, BootError};
use fleet_domain::{Capability, TaskOutcome, TaskRequest};
use futures::future::BoxFuture;

/// The capability this agent has; its name is the agent's id.
pub const CAPABILITY: Capability = Capability::Procurement;

const CARD: &str = include_str!("../agent-card.toml");
const SKILLS: &[(&str, &str)] = &[(
    "raise-purchase-order.toml",
    include_str!("../skills/raise-purchase-order.toml"),
)];

/// The procurement agent.
pub struct Procurement {
    core: AgentCore,
}

impl Procurement {
    /// Validate the card and skills and assemble the agent.
    pub fn boot(memory: ConversationMemory) -> Result<Self, BootError> {
        Ok(Self {
            core: AgentCore::boot(CAPABILITY, CARD, SKILLS, tools::services(), memory)?,
        })
    }
}

impl AgentHandler for Procurement {
    fn core(&self) -> &AgentCore {
        &self.core
    }

    /// Iteration 1 answers with the *shape* of the agent's decision: whom it
    /// brings in, or that it needs approval. The work itself, which calls
    /// the model through `self.core.mind()`, is added next.
    fn handle(&self, _task: TaskRequest) -> BoxFuture<'_, TaskOutcome> {
        // Buying stock spends money, so this agent never acts on its own.
        let outcome = TaskOutcome::NeedsApproval {
            reason: "a purchase order spends money and needs a human decision".to_owned(),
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
        assert_eq!(spec.id.as_str(), "procurement");
        assert_eq!(spec.card.skills.len(), SKILLS.len());
        Ok(())
    }
}
