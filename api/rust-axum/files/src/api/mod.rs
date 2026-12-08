//! HTTP layer: routes, JSON errors, CORS and request tracing.

use std::sync::Arc;
use std::time::Duration;

use axum::extract::{DefaultBodyLimit, Request};
use axum::http::StatusCode;
use axum::http::{header, HeaderValue, Method};
use axum::middleware::{self, Next};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::Router;
use tower_http::cors::{AllowOrigin, Any, CorsLayer};
use tower_http::timeout::{RequestBodyDeadlineLayer, TimeoutLayer};
use tower_http::trace::{DefaultOnResponse, TraceLayer};
use tracing::Level;

use crate::cache::Cache;
use crate::item::ItemStore;

mod error;
mod health;
mod items;

/// Caps JSON request bodies; larger bodies get 413.
const MAX_BODY_BYTES: usize = 1 << 20;

#[derive(Clone)]
pub struct AppState {
    pub items: Arc<dyn ItemStore>,
    /// Redis or in-memory cache; the item endpoints do not use it.
    pub cache: Arc<Cache>,
    /// Reported by /health.
    pub service: String,
}

/// Builds the router. `cors_origins` empty or containing `*` allows any
/// origin; otherwise only the listed origins are echoed back.
pub fn router(state: AppState, cors_origins: &[String]) -> Router {
    build(state, cors_origins, None)
}

/// Like [`router`], with request limits: the whole request body must arrive
/// within `read_timeout` (SERVER_READ_TIMEOUT) and the request must finish
/// within `write_timeout` (SERVER_WRITE_TIMEOUT), else 408. The limits sit
/// inside the CORS layer, so a 408 is a JSON error with CORS headers.
pub fn router_with_timeouts(
    state: AppState,
    cors_origins: &[String],
    read_timeout: Duration,
    write_timeout: Duration,
) -> Router {
    build(state, cors_origins, Some((read_timeout, write_timeout)))
}

fn build(
    state: AppState,
    cors_origins: &[String],
    timeouts: Option<(Duration, Duration)>,
) -> Router {
    let router = Router::new()
        .route("/health", get(health::health))
        .route("/api/v1/health", get(health::health))
        .route("/ready", get(health::ready))
        .route("/api/v1/ready", get(health::ready))
        .route("/api/v1/items", get(items::list).post(items::create))
        .route(
            "/api/v1/items/{id}",
            get(items::get).put(items::update).delete(items::delete),
        )
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES));
    let router = match timeouts {
        Some((read, write)) => router
            .layer(RequestBodyDeadlineLayer::new(read))
            .layer(TimeoutLayer::with_status_code(
                StatusCode::REQUEST_TIMEOUT,
                write,
            ))
            .layer(middleware::from_fn(timeout_json)),
        None => router,
    };
    router
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(|req: &axum::http::Request<_>| {
                    tracing::info_span!("request", method = %req.method(), path = %req.uri().path())
                })
                .on_response(DefaultOnResponse::new().level(Level::INFO)),
        )
        .layer(cors_layer(cors_origins))
        .layer(middleware::from_fn(preflight_no_content))
        .with_state(state)
}

/// Gives the timeout layer's empty 408 the API's JSON error body.
async fn timeout_json(req: Request, next: Next) -> Response {
    let res = next.run(req).await;
    if res.status() == StatusCode::REQUEST_TIMEOUT
        && !res.headers().contains_key(header::CONTENT_TYPE)
    {
        return (
            StatusCode::REQUEST_TIMEOUT,
            axum::Json(serde_json::json!({"error": "request timeout"})),
        )
            .into_response();
    }
    res
}

/// tower-http answers preflights with 200; the API contract is 204.
async fn preflight_no_content(req: Request, next: Next) -> Response {
    let is_options = req.method() == Method::OPTIONS;
    let mut res = next.run(req).await;
    if is_options && res.status() == StatusCode::OK {
        *res.status_mut() = StatusCode::NO_CONTENT;
    }
    res
}

fn cors_layer(origins: &[String]) -> CorsLayer {
    let allow_origin = if origins.is_empty() || origins.iter().any(|o| o == "*") {
        AllowOrigin::from(Any)
    } else {
        AllowOrigin::list(origins.iter().filter_map(|o| HeaderValue::from_str(o).ok()))
    };
    CorsLayer::new()
        .allow_origin(allow_origin)
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PUT,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION])
}

#[cfg(test)]
mod tests;
