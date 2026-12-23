//! One agent on the roster.

use fleet_domain::wire::AgentSummary;
use leptos::prelude::*;

use crate::components::stat::Stat;
use crate::components::status_light::StatusLight;

/// An agent's name, what it does, its skills and tools, and whether it is
/// answering.
#[component]
pub fn AgentPanel(
    /// The agent.
    agent: AgentSummary,
) -> impl IntoView {
    let approval = agent.requires_approval;
    view! {
        <section class="frame">
            <header class="frame-head">
                <span class="frame-title">
                    {agent.name.to_uppercase()}
                    <Show when=move || approval>
                        <span class="tag">"APPROVAL"</span>
                    </Show>
                </span>
                <StatusLight
                    on=agent.healthy
                    label=if agent.healthy { "UP" } else { "DOWN" }
                />
            </header>
            <p class="agent-about">{agent.description}</p>
            <Stat label="Id" value=agent.id />
            <Stat label="Skills" value=agent.skills.join(", ") />
            <Stat label="Tools" value=agent.tools.join(", ") />
        </section>
    }
}
