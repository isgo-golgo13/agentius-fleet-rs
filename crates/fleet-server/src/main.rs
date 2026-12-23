//! `fleet`: every agent in one process, behind one API.
//!
//! Each agent is a library. This binary mounts all of them on an in-process
//! bus, registers their cards, and serves the orchestrator over HTTP. The
//! same agent libraries also build as one binary each (`agents/*`); how the
//! fleet is cut into processes is a deployment decision, not a code change.

mod error;
mod routes;
mod settings;
mod state;

use std::net::SocketAddr;

use anyhow::Context;
use tokio::net::TcpListener;
use tracing_subscriber::EnvFilter;

use crate::settings::Settings;
use crate::state::AppState;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // A `.env` file is optional; the process environment always wins over it.
    dotenvy::dotenv().ok();

    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into()))
        .init();

    let settings = Settings::from_env()?;
    let bind: SocketAddr = settings
        .bind
        .parse()
        .with_context(|| format!("BIND is `{}`, expected host:port", settings.bind))?;

    let state = AppState::boot(&settings).await?;
    let app = routes::router(state, &settings.frontend_dist);

    let listener = TcpListener::bind(bind)
        .await
        .with_context(|| format!("cannot listen on {bind}"))?;
    tracing::info!(%bind, environment = %settings.environment, "fleet is serving");

    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown())
        .await
        .context("the server stopped with an error")
}

/// Resolves on Ctrl-C or, on Unix, SIGTERM.
async fn shutdown() {
    let ctrl_c = async {
        if let Err(error) = tokio::signal::ctrl_c().await {
            tracing::error!(%error, "cannot listen for Ctrl-C");
        }
    };

    #[cfg(unix)]
    let terminate = async {
        match tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()) {
            Ok(mut signal) => {
                signal.recv().await;
            }
            Err(error) => {
                tracing::error!(%error, "cannot listen for SIGTERM");
                std::future::pending::<()>().await;
            }
        }
    };
    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        () = ctrl_c => {},
        () = terminate => {},
    }
    tracing::info!("shutting down");
}
