//! Calls to `fleet-server`. Request and response types come from
//! `fleet-domain`, so this file cannot drift from the server.

use fleet_domain::wire::{ApiError, ApprovalDecision, FleetStatus, TaskView};
use fleet_domain::{FleetEvent, TaskId};
use gloo_net::http::{Request, Response};
use serde::Serialize;
use serde::de::DeserializeOwned;

/// Decode a 2xx body, or turn a failure into the server's own message.
async fn decode<T: DeserializeOwned>(response: Response) -> Result<T, String> {
    if response.ok() {
        return response
            .json::<T>()
            .await
            .map_err(|error| error.to_string());
    }
    let status = response.status();
    match response.json::<ApiError>().await {
        Ok(body) => Err(body.error),
        Err(_) => Err(format!("the server answered {status}")),
    }
}

async fn get<T: DeserializeOwned>(path: &str) -> Result<T, String> {
    let response = Request::get(path)
        .send()
        .await
        .map_err(|error| error.to_string())?;
    decode(response).await
}

async fn post<B: Serialize, T: DeserializeOwned>(path: &str, body: &B) -> Result<T, String> {
    let response = Request::post(path)
        .json(body)
        .map_err(|error| error.to_string())?
        .send()
        .await
        .map_err(|error| error.to_string())?;
    decode(response).await
}

/// `GET /api/fleet`
pub async fn fleet() -> Result<FleetStatus, String> {
    get("/api/fleet").await
}

/// `GET /api/tasks`
pub async fn tasks() -> Result<Vec<TaskView>, String> {
    get("/api/tasks").await
}

/// `POST /api/events`
pub async fn send_event(event: &FleetEvent) -> Result<Vec<TaskView>, String> {
    post("/api/events", event).await
}

/// `POST /api/approvals/{task}`
pub async fn decide(task: TaskId, approved: bool) -> Result<TaskView, String> {
    post(
        &format!("/api/approvals/{}", task.0),
        &ApprovalDecision { approved },
    )
    .await
}
