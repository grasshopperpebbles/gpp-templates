use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::Json;
use serde_json::{json, Value};

use super::error::{ApiError, ApiJson};
use super::AppState;
use crate::item::{CreateItem, Item, UpdateItem};

pub async fn list(State(state): State<AppState>) -> Result<Json<Value>, ApiError> {
    let items = state.items.list().await?;
    Ok(Json(json!({ "count": items.len(), "items": items })))
}

pub async fn create(
    State(state): State<AppState>,
    ApiJson(mut req): ApiJson<CreateItem>,
) -> Result<(StatusCode, Json<Item>), ApiError> {
    req.name = req.name.trim().to_string();
    if req.name.is_empty() {
        return Err(ApiError::bad_request("name is required"));
    }
    let created = state.items.create(req).await?;
    Ok((StatusCode::CREATED, Json(created)))
}

pub async fn get(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Item>, ApiError> {
    Ok(Json(state.items.get(&id).await?))
}

pub async fn update(
    State(state): State<AppState>,
    Path(id): Path<String>,
    ApiJson(mut req): ApiJson<UpdateItem>,
) -> Result<Json<Item>, ApiError> {
    if let Some(name) = req.name.as_mut() {
        *name = name.trim().to_string();
        if name.is_empty() {
            return Err(ApiError::bad_request("name must not be empty"));
        }
    }
    Ok(Json(state.items.update(&id, req).await?))
}

pub async fn delete(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, ApiError> {
    state.items.delete(&id).await?;
    Ok(StatusCode::NO_CONTENT)
}
