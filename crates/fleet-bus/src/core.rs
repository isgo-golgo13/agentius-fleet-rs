//! What every agent is made of.

use agent_a2a::{A2aError, CardSpec};
use agent_core::{AgentCard, AgentId, CoreError};
use agent_runtime::{AgentHandle, ConversationMemory, RuntimeConfig, RuntimeError, assemble};
use agent_skills::{SkillError, SkillSet, SkillSpec};
use agent_tools::ServiceEndpoint;
use fleet_domain::Capability;
use thiserror::Error;

/// An agent could not start.
#[derive(Debug, Error)]
pub enum BootError {
    /// The agent's id is malformed.
    #[error("agent id: {0}")]
    Id(#[from] CoreError),
    /// One of the agent's skill files is wrong.
    #[error("agent `{agent}`: {source}")]
    Skill {
        /// The agent.
        agent: &'static str,
        /// What is wrong.
        #[source]
        source: SkillError,
    },
    /// The agent's card is wrong.
    #[error("agent `{agent}`: {source}")]
    Card {
        /// The agent.
        agent: &'static str,
        /// What is wrong.
        #[source]
        source: A2aError,
    },
    /// The Rig agent could not be assembled.
    #[error("agent `{agent}`: {source}")]
    Runtime {
        /// The agent.
        agent: &'static str,
        /// What is wrong.
        #[source]
        source: Box<RuntimeError>,
    },
}

/// An agent's identity: who it is, what it can do, how others find it.
#[derive(Debug, Clone)]
pub struct AgentSpec {
    /// The agent's id; equal to its capability's name.
    pub id: AgentId,
    /// The one capability the agent has.
    pub capability: Capability,
    /// The agent's card, listing its loaded skills.
    pub card: AgentCard,
    /// The agent's skills.
    pub skills: SkillSet,
}

impl AgentSpec {
    /// Build a spec from an agent crate's embedded files. `skills` pairs a
    /// file name with its TOML text.
    pub fn compile(
        capability: Capability,
        card_toml: &str,
        skills: &[(&str, &str)],
    ) -> Result<Self, BootError> {
        let agent = capability.as_str();
        let mut set = SkillSet::new();
        for (name, text) in skills {
            let skill = SkillSpec::compile(text, name)
                .map_err(|source| BootError::Skill { agent, source })?;
            set.insert(skill)
                .map_err(|source| BootError::Skill { agent, source })?;
        }
        let card = CardSpec::compile(card_toml, "agent-card.toml", &set)
            .map_err(|source| BootError::Card { agent, source })?;
        Ok(Self {
            id: AgentId::parse(agent)?,
            capability,
            card,
            skills: set,
        })
    }
}

/// An agent's identity plus its mind: a Rig agent assembled by the chassis
/// from the agent's skills.
pub struct AgentCore {
    spec: AgentSpec,
    mind: AgentHandle,
}

impl AgentCore {
    /// Compile the spec and assemble the Rig agent. The model provider and
    /// model come from the environment (`AGENT_PROVIDER`, `AGENT_MODEL`) and
    /// are shared by the fleet; the agent's name is its capability.
    pub fn boot(
        capability: Capability,
        card_toml: &str,
        skills: &[(&str, &str)],
        services: Vec<ServiceEndpoint>,
        memory: ConversationMemory,
    ) -> Result<Self, BootError> {
        let agent = capability.as_str();
        let spec = AgentSpec::compile(capability, card_toml, skills)?;
        let runtime = |source: RuntimeError| BootError::Runtime {
            agent,
            source: Box::new(source),
        };
        let mut config = RuntimeConfig::from_env().map_err(runtime)?;
        config.name = spec.id.clone();
        let mind =
            assemble(&config, &spec.skills, services, Vec::new(), memory).map_err(runtime)?;
        Ok(Self { spec, mind })
    }

    /// The agent's identity.
    #[must_use]
    pub fn spec(&self) -> &AgentSpec {
        &self.spec
    }

    /// The agent's Rig agent, for the work that needs a model.
    #[must_use]
    pub fn mind(&self) -> &AgentHandle {
        &self.mind
    }
}
