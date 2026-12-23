//! The body of every per-agent binary.

use agent_runtime::ConversationMemory;
use rig_memory::MemoryStore;
use tracing_subscriber::EnvFilter;

use crate::{AgentHandler, BootError};

/// Boot one agent as its own process and keep it alive until Ctrl-C.
///
/// The process validates the agent's card and skills, assembles its Rig
/// agent, and logs its card. Joining the fleet bus over the network lands
/// with the bus transport; until then the all-in-one `fleet` binary is how
/// agents work together.
pub async fn run<A, F>(boot: F) -> Result<(), BootError>
where
    A: AgentHandler,
    F: FnOnce(ConversationMemory) -> Result<A, BootError>,
{
    dotenvy::dotenv().ok();
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let agent = boot(ConversationMemory::Local(MemoryStore::default()))?;
    let core = agent.core();
    tracing::info!(
        agent = %core.spec().id,
        capability = %core.spec().capability,
        skills = core.spec().skills.len(),
        tools = ?core.mind().tools(),
        "agent is up"
    );

    if let Err(error) = tokio::signal::ctrl_c().await {
        tracing::error!(%error, "cannot listen for Ctrl-C");
    }
    tracing::info!(agent = %core.spec().id, "shutting down");
    Ok(())
}
