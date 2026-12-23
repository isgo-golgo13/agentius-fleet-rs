//! How agents are reached.
//!
//! - [`AgentHandler`]: the contract every agent implements.
//! - [`AgentCore`]: what every agent is made of: its card, its skills, and a
//!   Rig agent assembled by the chassis. An agent crate adds only what is
//!   unique to it.
//! - [`Bus`] and [`LocalBus`]: delivery. `LocalBus` calls agents in the same
//!   process; a networked bus (Cap'n Proto over QUIC, `schemas/fleet.capnp`)
//!   implements the same trait.
//! - [`standalone::run`]: the body of every per-agent binary.

mod core;
mod local;
pub mod standalone;

pub use crate::core::{AgentCore, AgentSpec, BootError};
pub use local::LocalBus;

use std::future::Future;

use agent_core::AgentId;
use fleet_domain::{TaskOutcome, TaskRequest};
use futures::future::BoxFuture;
use thiserror::Error;

/// The contract every agent implements.
pub trait AgentHandler: Send + Sync + 'static {
    /// What the agent is made of.
    fn core(&self) -> &AgentCore;

    /// Do the task, or say why not.
    fn handle(&self, task: TaskRequest) -> BoxFuture<'_, TaskOutcome>;
}

/// Delivery failed.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum BusError {
    /// No agent with this id is on the bus.
    #[error("no agent named `{0}` is on the bus")]
    UnknownAgent(String),
    /// The agent is on the bus but did not answer.
    #[error("agent `{agent}` is unreachable: {reason}")]
    Unreachable {
        /// The agent.
        agent: String,
        /// Why.
        reason: String,
    },
}

/// Delivers a task to an agent and returns its answer.
pub trait Bus: Send + Sync {
    /// Hand `task` to `agent`.
    fn dispatch(
        &self,
        agent: &AgentId,
        task: TaskRequest,
    ) -> impl Future<Output = Result<TaskOutcome, BusError>> + Send;
}
