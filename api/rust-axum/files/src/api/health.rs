use std::time::Duration;

use axum::extract::State;
use axum::http::StatusCode;
use axum::response::IntoResponse;
use axum::Json;
use serde_json::json;

use super::AppState;

/// Bounds the database ping behind /ready.
const READY_TIMEOUT: Duration = Duration::from_secs(2);

/// Liveness: never touches the store.
pub async fn health(State(state): State<AppState>) -> impl IntoResponse {
    Json(json!({ "status": "ok", "service": state.service }))
}

/// Readiness: 200 when the store answers a ping (or is in memory), else 503.
pub async fn ready(State(state): State<AppState>) -> impl IntoResponse {
    if !state.items.is_database() {
        return (
            StatusCode::OK,
            Json(json!({ "status": "ready", "database": "memory" })),
        );
    }
    match tokio::time::timeout(READY_TIMEOUT, state.items.ping()).await {
        Ok(Ok(())) => (
            StatusCode::OK,
            Json(json!({ "status": "ready", "database": "ok" })),
        ),
        failure => {
            tracing::warn!(?failure, "readiness check failed");
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({ "status": "unavailable", "database": "unavailable" })),
            )
        }
    }
}
