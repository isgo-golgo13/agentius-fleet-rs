//! HTTP routes.

use std::path::Path as FsPath;

use agent_a2a::{JsonRpcRequest, JsonRpcResponse, dispatch};
use agent_core::AgentCard;
use axum::extract::{Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};
use fleet_domain::wire::{ApprovalDecision, FleetStatus, Health, TaskView};
use fleet_domain::{FleetEvent, TaskId};
use tower_http::services::{ServeDir, ServeFile};
use tower_http::trace::TraceLayer;

use crate::error::ApiFailure;
use crate::state::AppState;

/// The whole application: API routes first, then the deck's static files,
/// with `index.html` answering every other path so client-side routes load.
pub fn router(state: AppState, frontend_dist: &FsPath) -> Router {
    let deck =
        ServeDir::new(frontend_dist).fallback(ServeFile::new(frontend_dist.join("index.html")));

    Router::new()
        .route("/healthz", get(health))
        .route("/api/fleet", get(fleet))
        .route("/api/tasks", get(tasks))
        .route("/api/events", post(event))
        .route("/api/approvals/{task}", post(approval))
        .route("/agents/{agent}/.well-known/agent-card.json", get(card))
        .route("/agents/{agent}/a2a", post(a2a))
        .fallback_service(deck)
        .layer(TraceLayer::new_for_http())
        .with_state(state)
}

async fn health() -> Json<Health> {
    Json(Health {
        status: "ok".to_owned(),
        version: env!("CARGO_PKG_VERSION").to_owned(),
    })
}

async fn fleet(State(state): State<AppState>) -> Json<FleetStatus> {
    Json(state.fleet())
}

async fn tasks(State(state): State<AppState>) -> Json<Vec<TaskView>> {
    Json(state.orchestrator.tasks())
}

/// Inject an event. The response is the task tree the event produced.
async fn event(
    State(state): State<AppState>,
    Json(event): Json<FleetEvent>,
) -> Json<Vec<TaskView>> {
    let root = state.orchestrator.on_event(event).await;
    Json(state.orchestrator.tree(root))
}

async fn approval(
    State(state): State<AppState>,
    Path(task): Path<u64>,
    Json(decision): Json<ApprovalDecision>,
) -> Result<Json<TaskView>, ApiFailure> {
    let task = state.orchestrator.decide(TaskId(task), decision.approved)?;
    tracing::info!(task = %task.id, approved = decision.approved, "approval recorded");
    Ok(Json(task))
}

async fn card(
    State(state): State<AppState>,
    Path(agent): Path<String>,
) -> Result<Json<AgentCard>, ApiFailure> {
    state
        .orchestrator
        .registry()
        .card(&agent)
        .cloned()
        .map(Json)
        .ok_or_else(|| ApiFailure::NotFound(format!("no agent named `{agent}`")))
}

async fn a2a(
    State(state): State<AppState>,
    Path(agent): Path<String>,
    Json(request): Json<JsonRpcRequest>,
) -> Result<Json<JsonRpcResponse>, ApiFailure> {
    if state.orchestrator.registry().card(&agent).is_none() {
        return Err(ApiFailure::NotFound(format!("no agent named `{agent}`")));
    }
    Ok(Json(dispatch(request)))
}
