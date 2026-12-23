//! The supervisor.
//!
//! An event comes in. The orchestrator asks the registry who has the
//! capability to start, hands that agent a task over the bus, and follows
//! what comes back:
//!
//! - **Delegated**: open a child task per capability asked for and continue.
//! - **NeedsApproval**: park the task until a human decides.
//! - anything else: record it.
//!
//! Every task is a node in one tree, so an operator sees who did what for
//! whom. Two guards keep delegation finite: a depth limit, and one task per
//! capability per event.

use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::{Arc, Mutex, PoisonError};

use fleet_bus::Bus;
use fleet_domain::wire::TaskView;
use fleet_domain::{Capability, FleetEvent, TaskId, TaskOutcome, TaskRequest, TaskState};
use fleet_registry::Registry;
use thiserror::Error;

/// How many delegations deep a task may be.
pub const MAX_DEPTH: u8 = 4;

/// An orchestrator operation failed.
#[derive(Debug, Error, Clone, PartialEq, Eq)]
pub enum OrchestratorError {
    /// No task has this id.
    #[error("no task {0}")]
    UnknownTask(TaskId),
    /// A decision was sent for a task that is not waiting for one.
    #[error("task {id} is {state:?}, not awaiting approval")]
    NotAwaitingApproval {
        /// The task.
        id: TaskId,
        /// Its actual state.
        state: TaskState,
    },
}

/// The capability that takes an event first.
#[must_use]
pub fn first_responder(event: &FleetEvent) -> Capability {
    match event {
        FleetEvent::ShipmentDelayed { .. } | FleetEvent::CustomsHold { .. } => {
            Capability::Exceptions
        }
        FleetEvent::StockLow { .. } => Capability::Inventory,
        FleetEvent::DemandSpike { .. } => Capability::DemandForecast,
    }
}

#[derive(Debug, Default)]
struct State {
    next_id: u64,
    tasks: BTreeMap<TaskId, TaskView>,
}

/// Routes events, delegates tasks, tracks the task tree, gates approvals.
pub struct Orchestrator<B> {
    registry: Arc<Registry>,
    bus: B,
    // A plain mutex: held for a few instructions, never across an await.
    state: Mutex<State>,
}

impl<B: Bus> Orchestrator<B> {
    /// An orchestrator over `registry` and `bus`.
    pub fn new(registry: Arc<Registry>, bus: B) -> Self {
        Self {
            registry,
            bus,
            state: Mutex::new(State::default()),
        }
    }

    /// The registry the orchestrator consults.
    #[must_use]
    pub fn registry(&self) -> &Registry {
        &self.registry
    }

    fn open(
        &self,
        parent: Option<TaskId>,
        depth: u8,
        capability: Capability,
        event: &FleetEvent,
    ) -> TaskId {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        state.next_id += 1;
        let id = TaskId(state.next_id);
        let agent = self
            .registry
            .who_can(capability)
            .map_or_else(|| "unassigned".to_owned(), |spec| spec.id.to_string());
        state.tasks.insert(
            id,
            TaskView {
                id,
                parent,
                depth,
                agent,
                capability,
                summary: event.summary(),
                state: TaskState::Running,
                note: None,
            },
        );
        id
    }

    fn settle(&self, id: TaskId, state: TaskState, note: Option<String>) {
        let mut guard = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(task) = guard.tasks.get_mut(&id) {
            task.state = state;
            task.note = note;
        }
    }

    /// Start work on `event` and follow every delegation to its end.
    /// Returns the root task's id; the tree is read with [`Self::tree`].
    pub async fn on_event(&self, event: FleetEvent) -> TaskId {
        let first = first_responder(&event);
        let root = self.open(None, 0, first, &event);
        let mut asked = BTreeSet::from([first]);
        let mut queue = VecDeque::from([(root, None, first, 0_u8)]);

        while let Some((id, parent, capability, depth)) = queue.pop_front() {
            let Some(spec) = self.registry.who_can(capability) else {
                self.settle(
                    id,
                    TaskState::Failed,
                    Some(format!("no agent has the `{capability}` capability")),
                );
                continue;
            };
            let request = TaskRequest {
                id,
                parent,
                capability,
                event: event.clone(),
            };
            let outcome = match self.bus.dispatch(&spec.id, request).await {
                Ok(outcome) => {
                    self.registry.set_healthy(&spec.id, true);
                    outcome
                }
                Err(error) => {
                    self.registry.set_healthy(&spec.id, false);
                    tracing::error!(task = %id, agent = %spec.id, %error, "dispatch failed");
                    self.settle(id, TaskState::Failed, Some(error.to_string()));
                    continue;
                }
            };
            tracing::info!(task = %id, agent = %spec.id, ?outcome, "task answered");

            match outcome {
                TaskOutcome::Completed { summary } => {
                    self.settle(id, TaskState::Completed, Some(summary));
                }
                TaskOutcome::Deferred { reason } => {
                    self.settle(id, TaskState::Deferred, Some(reason));
                }
                TaskOutcome::Failed { reason } => {
                    self.settle(id, TaskState::Failed, Some(reason));
                }
                TaskOutcome::NeedsApproval { reason } => {
                    self.settle(id, TaskState::AwaitingApproval, Some(reason));
                }
                TaskOutcome::Delegated { to } => {
                    if depth >= MAX_DEPTH {
                        self.settle(
                            id,
                            TaskState::Failed,
                            Some(format!("delegation deeper than {MAX_DEPTH} was refused")),
                        );
                        continue;
                    }
                    let mut opened = Vec::new();
                    for next in to {
                        // One task per capability per event: an agent that
                        // asks for a capability already at work is not
                        // given a second copy, which also stops loops.
                        if asked.insert(next) {
                            let child = self.open(Some(id), depth + 1, next, &event);
                            queue.push_back((child, Some(id), next, depth + 1));
                            opened.push(next.as_str());
                        }
                    }
                    let note = if opened.is_empty() {
                        "asked for capabilities already at work".to_owned()
                    } else {
                        format!("delegated to {}", opened.join(", "))
                    };
                    self.settle(id, TaskState::Delegated, Some(note));
                }
            }
        }
        root
    }

    /// Record a human's decision on a task that is awaiting approval.
    ///
    /// The decision is recorded and shown; carrying out an approved action
    /// belongs to the agent's own work and is added with it.
    pub fn decide(&self, id: TaskId, approved: bool) -> Result<TaskView, OrchestratorError> {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        let task = state
            .tasks
            .get_mut(&id)
            .ok_or(OrchestratorError::UnknownTask(id))?;
        if task.state != TaskState::AwaitingApproval {
            return Err(OrchestratorError::NotAwaitingApproval {
                id,
                state: task.state,
            });
        }
        task.state = if approved {
            TaskState::Approved
        } else {
            TaskState::Rejected
        };
        Ok(task.clone())
    }

    /// Every task, oldest first.
    #[must_use]
    pub fn tasks(&self) -> Vec<TaskView> {
        let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        state.tasks.values().cloned().collect()
    }

    /// The task `root` and everything delegated beneath it, oldest first.
    #[must_use]
    pub fn tree(&self, root: TaskId) -> Vec<TaskView> {
        let state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        let mut members = BTreeSet::from([root]);
        // Ids only grow, so a parent is always visited before its children.
        for task in state.tasks.values() {
            if task.parent.is_some_and(|parent| members.contains(&parent)) {
                members.insert(task.id);
            }
        }
        state
            .tasks
            .values()
            .filter(|task| members.contains(&task.id))
            .cloned()
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use agent_core::AgentId;
    use fleet_bus::{AgentSpec, BusError};
    use fleet_domain::Sku;

    const CARD: &str = r#"
name = "stub"
description = "Stub agent."
version = "0.1.0"

[[interfaces]]
url = "http://localhost:8080/a2a"
binding = "JSONRPC"
"#;

    /// A bus that answers from a table instead of calling agents.
    struct Scripted(fn(Capability) -> Result<TaskOutcome, BusError>);

    impl Bus for Scripted {
        async fn dispatch(
            &self,
            _agent: &AgentId,
            task: TaskRequest,
        ) -> Result<TaskOutcome, BusError> {
            (self.0)(task.capability)
        }
    }

    fn registry(capabilities: &[Capability]) -> Result<Arc<Registry>, Box<dyn std::error::Error>> {
        let mut registry = Registry::new();
        for capability in capabilities {
            registry.register(AgentSpec::compile(*capability, CARD, &[])?)?;
        }
        Ok(Arc::new(registry))
    }

    fn stock_low() -> Result<FleetEvent, Box<dyn std::error::Error>> {
        Ok(FleetEvent::StockLow {
            sku: Sku::parse("PUMP-204")?,
            on_hand: 3,
        })
    }

    fn deferred() -> TaskOutcome {
        TaskOutcome::Deferred {
            reason: "later".to_owned(),
        }
    }

    #[tokio::test]
    async fn low_stock_reaches_the_approval_gate() -> Result<(), Box<dyn std::error::Error>> {
        let bus = Scripted(|capability| {
            Ok(match capability {
                Capability::Inventory => TaskOutcome::Delegated {
                    to: vec![Capability::Procurement],
                },
                Capability::Procurement => TaskOutcome::NeedsApproval {
                    reason: "spends money".to_owned(),
                },
                _ => deferred(),
            })
        });
        let orchestrator = Orchestrator::new(
            registry(&[Capability::Inventory, Capability::Procurement])?,
            bus,
        );

        let root = orchestrator.on_event(stock_low()?).await;
        let tree = orchestrator.tree(root);
        let states: Vec<(Capability, TaskState, u8)> = tree
            .iter()
            .map(|task| (task.capability, task.state, task.depth))
            .collect();
        assert_eq!(
            states,
            vec![
                (Capability::Inventory, TaskState::Delegated, 0),
                (Capability::Procurement, TaskState::AwaitingApproval, 1),
            ]
        );

        let gate = tree.last().ok_or("empty tree")?.id;
        assert!(matches!(
            orchestrator.decide(root, true),
            Err(OrchestratorError::NotAwaitingApproval { .. })
        ));
        assert_eq!(orchestrator.decide(gate, true)?.state, TaskState::Approved);
        assert!(orchestrator.decide(gate, false).is_err());
        assert_eq!(
            orchestrator.decide(TaskId(999), true),
            Err(OrchestratorError::UnknownTask(TaskId(999)))
        );
        Ok(())
    }

    #[tokio::test]
    async fn agents_that_delegate_in_a_circle_do_not_loop() -> Result<(), Box<dyn std::error::Error>>
    {
        // Inventory asks for procurement, procurement asks for inventory.
        let bus = Scripted(|capability| {
            Ok(match capability {
                Capability::Inventory => TaskOutcome::Delegated {
                    to: vec![Capability::Procurement],
                },
                _ => TaskOutcome::Delegated {
                    to: vec![Capability::Inventory],
                },
            })
        });
        let orchestrator = Orchestrator::new(
            registry(&[Capability::Inventory, Capability::Procurement])?,
            bus,
        );
        let root = orchestrator.on_event(stock_low()?).await;
        assert_eq!(orchestrator.tree(root).len(), 2);
        Ok(())
    }

    #[tokio::test]
    async fn a_missing_agent_and_a_dead_agent_fail_their_task_only()
    -> Result<(), Box<dyn std::error::Error>> {
        let bus = Scripted(|capability| match capability {
            Capability::Exceptions => Ok(TaskOutcome::Delegated {
                to: vec![
                    Capability::Routing,
                    Capability::Inventory,
                    Capability::Customs,
                ],
            }),
            Capability::Routing => Err(BusError::Unreachable {
                agent: "routing".to_owned(),
                reason: "timeout".to_owned(),
            }),
            _ => Ok(deferred()),
        });
        // Customs is not registered at all.
        let registry = registry(&[
            Capability::Exceptions,
            Capability::Routing,
            Capability::Inventory,
        ])?;
        let orchestrator = Orchestrator::new(Arc::clone(&registry), bus);

        let root = orchestrator
            .on_event(FleetEvent::ShipmentDelayed {
                shipment: "SHP-1".to_owned(),
                days: 4,
            })
            .await;
        let states: Vec<(Capability, TaskState)> = orchestrator
            .tree(root)
            .iter()
            .map(|task| (task.capability, task.state))
            .collect();
        assert_eq!(
            states,
            vec![
                (Capability::Exceptions, TaskState::Delegated),
                (Capability::Routing, TaskState::Failed),
                (Capability::Inventory, TaskState::Deferred),
                (Capability::Customs, TaskState::Failed),
            ]
        );
        assert!(!registry.is_healthy(&AgentId::parse("routing")?));
        assert!(registry.is_healthy(&AgentId::parse("inventory")?));
        assert_eq!(registry.missing().len(), 4);
        Ok(())
    }
}
