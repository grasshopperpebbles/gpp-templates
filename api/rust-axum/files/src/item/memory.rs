use std::collections::HashMap;
use std::sync::RwLock;

use async_trait::async_trait;
use chrono::Utc;
use uuid::Uuid;

use super::{
    parse_id, CreateItem, Item, ItemStore, StoreError, StoreResult, UpdateItem, DEFAULT_STATUS,
};

/// In-memory store. Data is lost on restart.
#[derive(Default)]
pub struct MemoryStore {
    items: RwLock<HashMap<Uuid, Item>>,
}

impl MemoryStore {
    pub fn new() -> Self {
        Self::default()
    }
}

fn poisoned<T>(_: T) -> StoreError {
    StoreError::Other("store lock poisoned".into())
}

#[async_trait]
impl ItemStore for MemoryStore {
    async fn list(&self) -> StoreResult<Vec<Item>> {
        let items = self.items.read().map_err(poisoned)?;
        let mut out: Vec<Item> = items.values().cloned().collect();
        out.sort_by_key(|i| (i.created_at, i.id));
        Ok(out)
    }

    async fn get(&self, id: &str) -> StoreResult<Item> {
        let id = parse_id(id)?;
        let items = self.items.read().map_err(poisoned)?;
        items.get(&id).cloned().ok_or(StoreError::NotFound)
    }

    async fn create(&self, req: CreateItem) -> StoreResult<Item> {
        let now = Utc::now();
        let status = match req.status {
            Some(s) if !s.is_empty() => s,
            _ => DEFAULT_STATUS.to_string(),
        };
        let item = Item {
            id: Uuid::new_v4(),
            name: req.name,
            description: req.description.unwrap_or_default(),
            status,
            metadata: req.metadata.unwrap_or_default(),
            created_at: now,
            updated_at: now,
        };
        let mut items = self.items.write().map_err(poisoned)?;
        items.insert(item.id, item.clone());
        Ok(item)
    }

    async fn update(&self, id: &str, req: UpdateItem) -> StoreResult<Item> {
        let id = parse_id(id)?;
        let mut items = self.items.write().map_err(poisoned)?;
        let item = items.get_mut(&id).ok_or(StoreError::NotFound)?;
        if let Some(name) = req.name {
            item.name = name;
        }
        if let Some(description) = req.description {
            item.description = description;
        }
        if let Some(status) = req.status {
            item.status = status;
        }
        if let Some(metadata) = req.metadata {
            item.metadata = metadata;
        }
        item.updated_at = Utc::now();
        Ok(item.clone())
    }

    async fn delete(&self, id: &str) -> StoreResult<()> {
        let id = parse_id(id)?;
        let mut items = self.items.write().map_err(poisoned)?;
        items.remove(&id).map(|_| ()).ok_or(StoreError::NotFound)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::time::Duration;

    fn named(name: &str) -> CreateItem {
        CreateItem {
            name: name.into(),
            ..Default::default()
        }
    }

    #[tokio::test]
    async fn create_sets_defaults() {
        let s = MemoryStore::new();
        let it = s.create(named("a")).await.unwrap();
        assert_eq!(it.status, "active");
        assert!(!it.id.is_nil());
        assert_eq!(it.created_at, it.updated_at);
        assert!(it.metadata.is_empty());
    }

    #[tokio::test]
    async fn list_oldest_first() {
        let s = MemoryStore::new();
        for n in ["a", "b", "c"] {
            s.create(named(n)).await.unwrap();
            tokio::time::sleep(Duration::from_millis(2)).await;
        }
        let names: Vec<_> = s
            .list()
            .await
            .unwrap()
            .into_iter()
            .map(|i| i.name)
            .collect();
        assert_eq!(names, ["a", "b", "c"]);
    }

    #[tokio::test]
    async fn get_unknown_and_non_uuid_are_not_found() {
        let s = MemoryStore::new();
        assert_eq!(
            s.get(&Uuid::new_v4().to_string()).await,
            Err(StoreError::NotFound)
        );
        assert_eq!(s.get("abc").await, Err(StoreError::NotFound));
    }

    #[tokio::test]
    async fn non_canonical_uuids_are_not_found() {
        let s = MemoryStore::new();
        let it = s
            .create(CreateItem {
                name: "a".into(),
                ..Default::default()
            })
            .await
            .unwrap();
        let canonical = it.id.to_string();
        assert!(s.get(&canonical).await.is_ok());
        for bad in [
            canonical.to_uppercase(),
            it.id.simple().to_string(),
            format!("{{{canonical}}}"),
            format!("urn:uuid:{canonical}"),
        ] {
            assert_eq!(s.get(&bad).await, Err(StoreError::NotFound), "{bad}");
        }
    }

    #[tokio::test]
    async fn update_partial_keeps_metadata_when_absent() {
        let s = MemoryStore::new();
        let it = s
            .create(CreateItem {
                name: "a".into(),
                metadata: Some([("k".to_string(), "v".to_string())].into()),
                ..Default::default()
            })
            .await
            .unwrap();
        let up = s
            .update(
                &it.id.to_string(),
                UpdateItem {
                    name: Some("b".into()),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        assert_eq!(up.name, "b");
        assert_eq!(up.metadata.get("k").map(String::as_str), Some("v"));
    }

    #[tokio::test]
    async fn update_replaces_metadata_when_present() {
        let s = MemoryStore::new();
        let it = s
            .create(CreateItem {
                name: "a".into(),
                metadata: Some([("k".to_string(), "v".to_string())].into()),
                ..Default::default()
            })
            .await
            .unwrap();
        let up = s
            .update(
                &it.id.to_string(),
                UpdateItem {
                    metadata: Some([("x".to_string(), "y".to_string())].into()),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        assert_eq!(up.metadata.len(), 1);
        assert_eq!(up.metadata.get("x").map(String::as_str), Some("y"));
    }

    #[tokio::test]
    async fn update_bumps_updated_at() {
        let s = MemoryStore::new();
        let it = s.create(named("a")).await.unwrap();
        tokio::time::sleep(Duration::from_millis(2)).await;
        let up = s
            .update(&it.id.to_string(), UpdateItem::default())
            .await
            .unwrap();
        assert!(up.updated_at > it.updated_at);
        assert_eq!(up.created_at, it.created_at);
    }

    #[tokio::test]
    async fn delete_then_get_is_not_found() {
        let s = MemoryStore::new();
        let it = s.create(named("a")).await.unwrap();
        let id = it.id.to_string();
        s.delete(&id).await.unwrap();
        assert_eq!(s.get(&id).await, Err(StoreError::NotFound));
    }

    #[tokio::test]
    async fn delete_unknown_is_not_found() {
        let s = MemoryStore::new();
        assert_eq!(
            s.delete(&Uuid::new_v4().to_string()).await,
            Err(StoreError::NotFound)
        );
    }

    #[tokio::test]
    async fn usable_as_trait_object() {
        let s: Arc<dyn ItemStore> = Arc::new(MemoryStore::new());
        assert!(!s.is_database());
        assert_eq!(s.ping().await, Ok(()));
    }
}
