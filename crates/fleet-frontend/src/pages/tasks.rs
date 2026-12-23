//! The tasks page: inject an event, watch the task tree, decide approvals.

use fleet_domain::wire::TaskView;
use fleet_domain::{FleetEvent, Sku, TaskId};
use leptos::prelude::*;
use leptos::task::spawn_local;

use crate::api;
use crate::components::frame::Frame;
use crate::components::stat::Stat;
use crate::components::task_row::TaskRow;

const TASKS_INFO: &str = "Each event starts one root task. An agent that needs another \
     capability delegates, which opens a child task one level in. DEFERRED means the agent \
     recognised the task and its work is not implemented yet.";

const INJECT_INFO: &str = "These buttons send a sample event to the orchestrator, the same way \
     an external system would through the events API.";

/// Sample events for the INJECT buttons.
fn samples() -> Vec<(&'static str, FleetEvent)> {
    let mut samples = vec![
        (
            "SHIPMENT DELAYED",
            FleetEvent::ShipmentDelayed {
                shipment: "SHP-1001".to_owned(),
                days: 4,
            },
        ),
        (
            "CUSTOMS HOLD",
            FleetEvent::CustomsHold {
                shipment: "SHP-1002".to_owned(),
            },
        ),
    ];
    if let Ok(sku) = Sku::parse("PUMP-204") {
        samples.push((
            "STOCK LOW",
            FleetEvent::StockLow {
                sku: sku.clone(),
                on_hand: 3,
            },
        ));
        samples.push(("DEMAND SPIKE", FleetEvent::DemandSpike { sku, factor: 2.5 }));
    }
    samples
}

/// `/tasks`
#[component]
pub fn TasksPage() -> impl IntoView {
    let tasks = RwSignal::new(Vec::<TaskView>::new());
    let fault = RwSignal::new(None::<String>);
    let busy = RwSignal::new(false);

    let refresh = move || {
        spawn_local(async move {
            match api::tasks().await {
                Ok(list) => {
                    tasks.set(list);
                    fault.set(None);
                }
                Err(reason) => fault.set(Some(reason)),
            }
        });
    };
    refresh();

    let inject = move |event: FleetEvent| {
        if busy.get_untracked() {
            return;
        }
        busy.set(true);
        spawn_local(async move {
            if let Err(reason) = api::send_event(&event).await {
                fault.set(Some(reason));
            }
            busy.set(false);
            refresh();
        });
    };

    let on_decide = Callback::new(move |(task, approved): (TaskId, bool)| {
        spawn_local(async move {
            if let Err(reason) = api::decide(task, approved).await {
                fault.set(Some(reason));
            }
            refresh();
        });
    });

    view! {
        <div class="grid">
            <Frame title="INJECT" info=INJECT_INFO>
                <div class="event-bar">
                    {samples()
                        .into_iter()
                        .map(|(label, event)| {
                            view! {
                                <button
                                    class="action"
                                    type="button"
                                    disabled=move || busy.get()
                                    on:click=move |_| inject(event.clone())
                                >
                                    {label}
                                </button>
                            }
                        })
                        .collect_view()}
                </div>
                {move || fault.get().map(|reason| view! { <Stat label="Fault" value=reason /> })}
            </Frame>
        </div>
        <div class="grid" style="margin-top: 1rem">
            <Frame title="TASKS" info=TASKS_INFO>
                <For each=move || tasks.get() key=|task| (task.id, task.state) let:task>
                    <TaskRow task=task on_decide=on_decide />
                </For>
                <Show when=move || tasks.get().is_empty()>
                    <Stat label="Tasks" value="0" />
                </Show>
            </Frame>
        </div>
    }
}
