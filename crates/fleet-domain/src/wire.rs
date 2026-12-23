//! Types that cross the HTTP boundary between `fleet-server` and
//! `fleet-frontend`.

use serde::{Deserialize, Serialize};

use crate::task::{Capability, TaskId, TaskState};

/// `GET /healthz`
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Health {
    /// Always `ok` when the server answers.
    pub status: String,
    /// Server crate version.
    pub version: String,
}

/// One agent on the roster.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AgentSummary {
    /// Agent id.
    pub id: String,
    /// Display name from the agent's card.
    pub name: String,
    /// What the agent does, from its card.
    pub description: String,
    /// The agent's capability.
    pub capability: Capability,
    /// Titles of the agent's skills.
    pub skills: Vec<String>,
    /// Tools registered on the agent.
    pub tools: Vec<String>,
    /// True when one of the agent's skills needs human approval.
    pub requires_approval: bool,
    /// True when the agent is answering.
    pub healthy: bool,
}

/// `GET /api/fleet`
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FleetStatus {
    /// Deployment environment label, read from the deployment.
    pub environment: String,
    /// Model provider shared by the fleet.
    pub provider: String,
    /// Model identifier shared by the fleet.
    pub model: String,
    /// Memory backend: `tikv` or `local`.
    pub memory: String,
    /// The roster.
    pub agents: Vec<AgentSummary>,
}

/// One node of the task tree.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TaskView {
    /// The task's id.
    pub id: TaskId,
    /// The task that delegated this one.
    pub parent: Option<TaskId>,
    /// How many delegations deep the task is; a root task is 0.
    pub depth: u8,
    /// The agent that holds the task.
    pub agent: String,
    /// The capability asked for.
    pub capability: Capability,
    /// What the task is about.
    pub summary: String,
    /// Where the task stands.
    pub state: TaskState,
    /// The agent's own words about the outcome, when it gave any.
    pub note: Option<String>,
}

/// `POST /api/approvals/{task}` request body.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApprovalDecision {
    /// True to approve, false to reject.
    pub approved: bool,
}

/// The body of every non-2xx API response.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiError {
    /// What went wrong, safe to show an operator.
    pub error: String,
}
