//! One task in the task tree.

use fleet_domain::wire::TaskView;
use fleet_domain::{TaskId, TaskState};
use leptos::prelude::*;

fn state_label(state: TaskState) -> (&'static str, &'static str) {
    match state {
        TaskState::Running => ("RUNNING", "state"),
        TaskState::Completed => ("COMPLETED", "state state-gold"),
        TaskState::Delegated => ("DELEGATED", "state"),
        TaskState::AwaitingApproval => ("AWAITING APPROVAL", "state state-gold"),
        TaskState::Approved => ("APPROVED", "state state-gold"),
        TaskState::Rejected => ("REJECTED", "state state-red"),
        TaskState::Deferred => ("DEFERRED", "state"),
        TaskState::Failed => ("FAILED", "state state-red"),
    }
}

/// A task, indented by how deep it sits under the event that started it.
/// A task awaiting approval carries APPROVE and REJECT buttons.
#[component]
pub fn TaskRow(
    /// The task.
    task: TaskView,
    /// Called with the task id and the decision when a button is pressed.
    on_decide: Callback<(TaskId, bool)>,
) -> impl IntoView {
    let (label, class) = state_label(task.state);
    let indent = format!("padding-left: {}rem", f32::from(task.depth) * 1.5);
    let id = task.id;
    let waiting = task.state == TaskState::AwaitingApproval;

    view! {
        <div class="task" style=indent>
            <span class="task-id">{id.to_string()}</span>
            <span class="task-agent">{task.agent.to_uppercase()}</span>
            <span class=class>{label}</span>
            <span class="task-note">{task.note.unwrap_or(task.summary)}</span>
            <Show when=move || waiting>
                <button class="action" type="button" on:click=move |_| on_decide.run((id, true))>
                    "APPROVE"
                </button>
                <button
                    class="action reject"
                    type="button"
                    on:click=move |_| on_decide.run((id, false))
                >
                    "REJECT"
                </button>
            </Show>
        </div>
    }
}
