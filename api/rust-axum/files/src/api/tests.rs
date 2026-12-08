use std::sync::Arc;

use async_trait::async_trait;
use axum::body::Body;
use axum::http::{header, Method, Request, StatusCode};
use axum::Router;
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;

use super::{router, AppState};
use crate::cache::Cache;
use crate::item::{CreateItem, Item, ItemStore, MemoryStore, StoreError, StoreResult, UpdateItem};

/// Store double: every call times out and the database is down.
struct FailingStore;

#[async_trait]
impl ItemStore for FailingStore {
    async fn list(&self) -> StoreResult<Vec<Item>> {
        Err(StoreError::Timeout)
    }
    async fn get(&self, _: &str) -> StoreResult<Item> {
        Err(StoreError::Timeout)
    }
    async fn create(&self, _: CreateItem) -> StoreResult<Item> {
        Err(StoreError::Timeout)
    }
    async fn update(&self, _: &str, _: UpdateItem) -> StoreResult<Item> {
        Err(StoreError::Timeout)
    }
    async fn delete(&self, _: &str) -> StoreResult<()> {
        Err(StoreError::Timeout)
    }
    async fn ping(&self) -> StoreResult<()> {
        Err(StoreError::Other("down".into()))
    }
    fn is_database(&self) -> bool {
        true
    }
}

fn app_with(store: Arc<dyn ItemStore>, origins: &[&str]) -> Router {
    let origins: Vec<String> = origins.iter().map(|s| s.to_string()).collect();
    router(
        AppState {
            items: store,
            cache: Arc::new(Cache::memory()),
            service: "svc".into(),
        },
        &origins,
    )
}

fn app() -> Router {
    app_with(Arc::new(MemoryStore::new()), &[])
}

fn req(method: Method, uri: &str, body: Option<&str>) -> Request<Body> {
    let mut b = Request::builder().method(method).uri(uri);
    if body.is_some() {
        b = b.header(header::CONTENT_TYPE, "application/json");
    }
    b.body(body.map_or_else(Body::empty, |s| Body::from(s.to_string())))
        .unwrap()
}

async fn send(app: &Router, r: Request<Body>) -> (StatusCode, Value) {
    let res = app.clone().oneshot(r).await.unwrap();
    let status = res.status();
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let v = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    (status, v)
}

#[tokio::test]
async fn health_ok() {
    for path in ["/health", "/api/v1/health"] {
        let (s, v) = send(&app(), req(Method::GET, path, None)).await;
        assert_eq!(s, StatusCode::OK);
        assert_eq!(v, json!({"status": "ok", "service": "svc"}));
    }
}

#[tokio::test]
async fn ready_memory() {
    let (s, v) = send(&app(), req(Method::GET, "/ready", None)).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v, json!({"status": "ready", "database": "memory"}));
}

#[tokio::test]
async fn ready_db_down_is_503_and_health_still_200() {
    let app = app_with(Arc::new(FailingStore), &[]);
    let (s, v) = send(&app, req(Method::GET, "/api/v1/ready", None)).await;
    assert_eq!(s, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(
        v,
        json!({"status": "unavailable", "database": "unavailable"})
    );
    let (s, _) = send(&app, req(Method::GET, "/health", None)).await;
    assert_eq!(s, StatusCode::OK);
}

#[tokio::test]
async fn create_201_then_get_200() {
    let app = app();
    let (s, v) = send(
        &app,
        req(
            Method::POST,
            "/api/v1/items",
            Some(r#"{"name":"  widget "}"#),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::CREATED);
    assert_eq!(v["name"], "widget");
    let id = v["id"].as_str().unwrap().to_string();
    let (s, v) = send(&app, req(Method::GET, &format!("/api/v1/items/{id}"), None)).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["id"], id.as_str());
    let (s, v) = send(&app, req(Method::GET, "/api/v1/items", None)).await;
    assert_eq!(s, StatusCode::OK);
    assert_eq!(v["count"], 1);
}

#[tokio::test]
async fn create_without_name_400() {
    for body in ["{}", r#"{"name":"   "}"#] {
        let (s, v) = send(&app(), req(Method::POST, "/api/v1/items", Some(body))).await;
        assert_eq!(s, StatusCode::BAD_REQUEST);
        assert_eq!(v, json!({"error": "name is required"}));
    }
}

#[tokio::test]
async fn malformed_json_400_with_error_body() {
    let (s, v) = send(
        &app(),
        req(Method::POST, "/api/v1/items", Some(r#"{"name": "#)),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert_eq!(v, json!({"error": "invalid JSON body"}));

    // Wrong content type is also an invalid body.
    let r = Request::builder()
        .method(Method::POST)
        .uri("/api/v1/items")
        .header(header::CONTENT_TYPE, "text/plain")
        .body(Body::from(r#"{"name":"x"}"#))
        .unwrap();
    let (s, v) = send(&app(), r).await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert_eq!(v, json!({"error": "invalid JSON body"}));
}

#[tokio::test]
async fn unknown_field_400() {
    let (s, v) = send(
        &app(),
        req(
            Method::POST,
            "/api/v1/items",
            Some(r#"{"name":"x","bogus":1}"#),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert_eq!(v, json!({"error": "invalid JSON body"}));
}

#[tokio::test]
async fn body_over_1mib_413() {
    let big = format!(r#"{{"name":"{}"}}"#, "a".repeat(1 << 20));
    let (s, v) = send(&app(), req(Method::POST, "/api/v1/items", Some(&big))).await;
    assert_eq!(s, StatusCode::PAYLOAD_TOO_LARGE);
    assert!(v["error"].is_string());
}

#[tokio::test]
async fn update_empty_name_400() {
    let app = app();
    let (_, v) = send(
        &app,
        req(Method::POST, "/api/v1/items", Some(r#"{"name":"a"}"#)),
    )
    .await;
    let id = v["id"].as_str().unwrap();
    let (s, v) = send(
        &app,
        req(
            Method::PUT,
            &format!("/api/v1/items/{id}"),
            Some(r#"{"name":""}"#),
        ),
    )
    .await;
    assert_eq!(s, StatusCode::BAD_REQUEST);
    assert_eq!(v, json!({"error": "name must not be empty"}));
}

#[tokio::test]
async fn get_unknown_404() {
    let (s, v) = send(&app(), req(Method::GET, "/api/v1/items/abc", None)).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
    assert_eq!(v, json!({"error": "item not found"}));
}

#[tokio::test]
async fn delete_204_then_404() {
    let app = app();
    let (_, v) = send(
        &app,
        req(Method::POST, "/api/v1/items", Some(r#"{"name":"a"}"#)),
    )
    .await;
    let uri = format!("/api/v1/items/{}", v["id"].as_str().unwrap());
    let (s, _) = send(&app, req(Method::DELETE, &uri, None)).await;
    assert_eq!(s, StatusCode::NO_CONTENT);
    let (s, _) = send(&app, req(Method::DELETE, &uri, None)).await;
    assert_eq!(s, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn store_timeout_503() {
    let app = app_with(Arc::new(FailingStore), &[]);
    let (s, v) = send(&app, req(Method::GET, "/api/v1/items", None)).await;
    assert_eq!(s, StatusCode::SERVICE_UNAVAILABLE);
    assert_eq!(v, json!({"error": "service unavailable"}));
}

fn preflight(origin: &str) -> Request<Body> {
    Request::builder()
        .method(Method::OPTIONS)
        .uri("/api/v1/items")
        .header(header::ORIGIN, origin)
        .header(header::ACCESS_CONTROL_REQUEST_METHOD, "POST")
        .body(Body::empty())
        .unwrap()
}

#[tokio::test]
async fn preflight_204_with_allow_origin() {
    let res = app().oneshot(preflight("http://a.test")).await.unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    assert_eq!(res.headers()[header::ACCESS_CONTROL_ALLOW_ORIGIN], "*");
    assert!(res
        .headers()
        .contains_key(header::ACCESS_CONTROL_ALLOW_METHODS));
}

#[tokio::test]
async fn cors_restricted_origin_not_echoed_for_other_origin() {
    let app = app_with(Arc::new(MemoryStore::new()), &["http://a.test"]);
    let res = app
        .clone()
        .oneshot(preflight("http://a.test"))
        .await
        .unwrap();
    assert_eq!(
        res.headers()[header::ACCESS_CONTROL_ALLOW_ORIGIN],
        "http://a.test"
    );
    let res = app.oneshot(preflight("http://evil.test")).await.unwrap();
    assert!(!res
        .headers()
        .contains_key(header::ACCESS_CONTROL_ALLOW_ORIGIN));
}

/// Store double: list never answers in time.
struct SlowStore;

#[async_trait]
impl ItemStore for SlowStore {
    async fn list(&self) -> StoreResult<Vec<Item>> {
        tokio::time::sleep(std::time::Duration::from_secs(5)).await;
        Ok(vec![])
    }
    async fn get(&self, _: &str) -> StoreResult<Item> {
        Err(StoreError::NotFound)
    }
    async fn create(&self, _: CreateItem) -> StoreResult<Item> {
        Err(StoreError::NotFound)
    }
    async fn update(&self, _: &str, _: UpdateItem) -> StoreResult<Item> {
        Err(StoreError::NotFound)
    }
    async fn delete(&self, _: &str) -> StoreResult<()> {
        Err(StoreError::NotFound)
    }
}

#[tokio::test]
async fn request_timeout_is_json_408_with_cors_headers() {
    let app = super::router_with_timeouts(
        AppState {
            items: Arc::new(SlowStore),
            cache: Arc::new(Cache::memory()),
            service: "svc".into(),
        },
        &[],
        std::time::Duration::from_secs(10),
        std::time::Duration::from_millis(50),
    );
    let mut r = req(Method::GET, "/api/v1/items", None);
    r.headers_mut()
        .insert(header::ORIGIN, "http://a.test".parse().unwrap());
    let res = app.oneshot(r).await.unwrap();
    assert_eq!(res.status(), StatusCode::REQUEST_TIMEOUT);
    assert_eq!(res.headers()[header::ACCESS_CONTROL_ALLOW_ORIGIN], "*");
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let v: Value = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(v, json!({"error": "request timeout"}));
}
