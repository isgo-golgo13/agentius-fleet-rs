//! API failures as HTTP responses.

use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use fleet_domain::wire::ApiError;
use fleet_orchestrator::OrchestratorError;
use thiserror::Error;

/// Why a request failed.
#[derive(Debug, Error)]
pub enum ApiFailure {
    /// The thing asked for does not exist.
    #[error("{0}")]
    NotFound(String),
    /// The orchestrator refused the operation.
    #[error("{0}")]
    Orchestrator(#[from] OrchestratorError),
}

impl IntoResponse for ApiFailure {
    fn into_response(self) -> Response {
        let status = match &self {
            Self::NotFound(_) | Self::Orchestrator(OrchestratorError::UnknownTask(_)) => {
                StatusCode::NOT_FOUND
            }
            Self::Orchestrator(OrchestratorError::NotAwaitingApproval { .. }) => {
                StatusCode::CONFLICT
            }
        };
        let body = ApiError {
            error: self.to_string(),
        };
        (status, Json(body)).into_response()
    }
}
