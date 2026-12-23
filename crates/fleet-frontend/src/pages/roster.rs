//! The roster page: the fleet and every agent in it.

use leptos::prelude::*;

use crate::app::{Link, LinkSignal};
use crate::components::agent_panel::AgentPanel;
use crate::components::frame::Frame;
use crate::components::stat::Stat;

const FLEET_INFO: &str = "Every agent shares one chassis: the same runtime, memory and tools. \
     An agent differs only in its card, its skills and the services it calls. An agent marked \
     APPROVAL never acts until a human approves.";

/// `/`
#[component]
pub fn RosterPage() -> impl IntoView {
    let link = expect_context::<LinkSignal>();

    view! {
        {move || match link.get() {
            Link::Connecting => view! { <p class="down">"LINKING"</p> }.into_any(),
            Link::Down(reason) => view! {
                <Frame title="LINK">
                    <p class="down">"SERVER DOWN"</p>
                    <Stat label="Reason" value=reason />
                </Frame>
            }
                .into_any(),
            Link::Up(status) => {
                let count = status.agents.len();
                let panels = status
                    .agents
                    .into_iter()
                    .map(|agent| view! { <AgentPanel agent=agent /> })
                    .collect_view();
                view! {
                    <div class="grid">
                        <Frame title="FLEET" info=FLEET_INFO>
                            <Stat label="Agents" value=count.to_string() />
                            <Stat label="Provider" value=status.provider />
                            <Stat label="Model" value=status.model />
                            <Stat label="Memory" value=status.memory.to_uppercase() />
                        </Frame>
                    </div>
                    <div class="grid" style="margin-top: 1rem">{panels}</div>
                }
                    .into_any()
            }
        }}
    }
}
