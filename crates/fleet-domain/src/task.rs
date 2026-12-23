//! Tasks: the unit of work the orchestrator hands to an agent.

use std::fmt;

use serde::{Deserialize, Serialize};

use crate::event::FleetEvent;

/// What an agent can do. One agent per capability.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Capability {
    /// Predict demand.
    DemandForecast,
    /// Know and protect stock levels.
    Inventory,
    /// Buy stock. Spends money, so its work is gated by approval.
    Procurement,
    /// Choose and change routes.
    Routing,
    /// Follow shipments with carriers.
    CarrierTracking,
    /// Clear goods through borders.
    Customs,
    /// Triage anything that went wrong.
    Exceptions,
}

impl Capability {
    /// Every capability, in a stable order.
    pub const ALL: [Self; 7] = [
        Self::DemandForecast,
        Self::Inventory,
        Self::Procurement,
        Self::Routing,
        Self::CarrierTracking,
        Self::Customs,
        Self::Exceptions,
    ];

    /// The capability's name, which is also the id of the agent that has it.
    #[must_use]
    pub fn as_str(self) -> &'static str {
        match self {
            Self::DemandForecast => "demand-forecast",
            Self::Inventory => "inventory",
            Self::Procurement => "procurement",
            Self::Routing => "routing",
            Self::CarrierTracking => "carrier-tracking",
            Self::Customs => "customs",
            Self::Exceptions => "exceptions",
        }
    }
}

impl fmt::Display for Capability {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Identifies one task in the task tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(transparent)]
pub struct TaskId(pub u64);

impl fmt::Display for TaskId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "T{}", self.0)
    }
}

/// Work handed to one agent.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TaskRequest {
    /// The task's id.
    pub id: TaskId,
    /// The task that delegated this one; `None` for a root task.
    pub parent: Option<TaskId>,
    /// The capability asked for.
    pub capability: Capability,
    /// The event the work is about.
    pub event: FleetEvent,
}

/// What an agent did with a task.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "outcome", rename_all = "snake_case")]
pub enum TaskOutcome {
    /// The agent finished the work.
    Completed {
        /// What it did.
        summary: String,
    },
    /// The agent needs other capabilities to continue.
    Delegated {
        /// The capabilities it asks for.
        to: Vec<Capability>,
    },
    /// The agent will not act until a human approves.
    NeedsApproval {
        /// Why approval is needed.
        reason: String,
    },
    /// The agent recognised the task but the work is not implemented yet.
    Deferred {
        /// What is missing.
        reason: String,
    },
    /// The agent tried and failed.
    Failed {
        /// What went wrong.
        reason: String,
    },
}

/// Where a task stands in the orchestrator's task tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaskState {
    /// Handed to an agent, no answer yet.
    Running,
    /// Finished.
    Completed,
    /// Split into child tasks.
    Delegated,
    /// Waiting for a human decision.
    AwaitingApproval,
    /// A human approved.
    Approved,
    /// A human rejected.
    Rejected,
    /// Recognised, work not implemented yet.
    Deferred,
    /// Failed.
    Failed,
}
