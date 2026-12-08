//! Item model and the persistence seam the HTTP layer depends on.

use std::collections::HashMap;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

pub mod memory;
pub mod postgres;

pub use memory::MemoryStore;
pub use postgres::PostgresStore;

/// Status of an item created without one.
pub const DEFAULT_STATUS: &str = "active";

/// Errors a store can return. The HTTP layer maps `NotFound` to 404,
/// `Timeout` to 503 and anything else to 500.
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum StoreError {
    #[error("item not found")]
    NotFound,
    #[error("store timed out")]
    Timeout,
    #[error("{0}")]
    Other(String),
}

pub type StoreResult<T> = Result<T, StoreError>;

/// A generic item entity.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub id: Uuid,
    pub name: String,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub description: String,
    pub status: String,
    #[serde(default, skip_serializing_if = "HashMap::is_empty")]
    pub metadata: HashMap<String, String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

/// Request body for creating an item.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct CreateItem {
    pub name: String,
    pub description: Option<String>,
    pub status: Option<String>,
    pub metadata: Option<HashMap<String, String>>,
}

/// Request body for updating an item. Absent fields are left unchanged.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct UpdateItem {
    pub name: Option<String>,
    pub description: Option<String>,
    pub status: Option<String>,
    pub metadata: Option<HashMap<String, String>>,
}

/// A non-canonical or non-UUID id cannot name an item, so it is `NotFound`.
/// Only the canonical lower-case hyphenated form is accepted, in every store.
pub(crate) fn parse_id(id: &str) -> StoreResult<Uuid> {
    match Uuid::parse_str(id) {
        Ok(u) if u.hyphenated().to_string() == id => Ok(u),
        _ => Err(StoreError::NotFound),
    }
}

/// Persistence seam. Ids are strings so a malformed id is the store's
/// `NotFound`, not a routing error. Use as `Arc<dyn ItemStore>`.
#[async_trait]
pub trait ItemStore: Send + Sync {
    async fn list(&self) -> StoreResult<Vec<Item>>;
    async fn get(&self, id: &str) -> StoreResult<Item>;
    async fn create(&self, req: CreateItem) -> StoreResult<Item>;
    async fn update(&self, id: &str, req: UpdateItem) -> StoreResult<Item>;
    async fn delete(&self, id: &str) -> StoreResult<()>;

    /// Readiness check; stores without a backing service are always ready.
    async fn ping(&self) -> StoreResult<()> {
        Ok(())
    }

    /// True for stores backed by a database.
    fn is_database(&self) -> bool {
        false
    }
}
