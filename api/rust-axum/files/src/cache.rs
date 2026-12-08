//! Optional cache: Redis when `REDIS_URL` is set and reachable, otherwise an
//! in-memory map. Initialized in `main` and available to handlers; the item
//! endpoints do not use it.
//!
//! ```ignore
//! let cache = Cache::init(cfg.redis_url.as_deref()).await;
//! cache.set("user:123", "value", Duration::from_secs(3600)).await;
//! let v = cache.get("user:123").await; // Some("value")
//! cache.delete("user:123").await;
//! ```

use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use redis::aio::ConnectionManager;
use redis::AsyncCommands;

type MemoryMap = Arc<Mutex<HashMap<String, (String, Instant)>>>;

/// Cache backend. Cheap to clone; clones share the same data.
#[derive(Clone)]
pub enum Cache {
    Memory(MemoryMap),
    Redis(ConnectionManager),
}

impl Cache {
    /// An in-memory cache.
    pub fn memory() -> Self {
        Cache::Memory(Arc::default())
    }

    /// Redis when `redis_url` is set and reachable within 5s, else memory
    /// (with a warning when Redis was requested).
    pub async fn init(redis_url: Option<&str>) -> Self {
        let Some(url) = redis_url.filter(|u| !u.is_empty()) else {
            return Self::memory();
        };
        match connect(url).await {
            Ok(conn) => Cache::Redis(conn),
            Err(e) => {
                tracing::warn!(error = %e, "Redis not available, using in-memory cache");
                Self::memory()
            }
        }
    }

    pub async fn get(&self, key: &str) -> Option<String> {
        match self {
            Cache::Memory(map) => {
                let mut map = map.lock().ok()?;
                match map.get(key) {
                    Some((v, exp)) if *exp > Instant::now() => Some(v.clone()),
                    Some(_) => {
                        map.remove(key);
                        None
                    }
                    None => None,
                }
            }
            Cache::Redis(conn) => {
                let mut conn = conn.clone();
                conn.get::<_, Option<String>>(key)
                    .await
                    .unwrap_or_else(|e| {
                        tracing::error!(error = %e, key, "redis get error");
                        None
                    })
            }
        }
    }

    pub async fn set(&self, key: &str, value: &str, ttl: Duration) {
        match self {
            Cache::Memory(map) => {
                if let Ok(mut map) = map.lock() {
                    let now = Instant::now();
                    map.retain(|_, (_, exp)| *exp > now); // drop expired entries
                    map.insert(key.to_string(), (value.to_string(), now + ttl));
                }
            }
            Cache::Redis(conn) => {
                let mut conn = conn.clone();
                let ms = (ttl.as_millis() as u64).max(1);
                if let Err(e) = conn.pset_ex::<_, _, ()>(key, value, ms).await {
                    tracing::error!(error = %e, key, "redis set error");
                }
            }
        }
    }

    pub async fn delete(&self, key: &str) {
        match self {
            Cache::Memory(map) => {
                if let Ok(mut map) = map.lock() {
                    map.remove(key);
                }
            }
            Cache::Redis(conn) => {
                let mut conn = conn.clone();
                if let Err(e) = conn.del::<_, ()>(key).await {
                    tracing::error!(error = %e, key, "redis delete error");
                }
            }
        }
    }
}

async fn connect(url: &str) -> Result<ConnectionManager, Box<dyn std::error::Error>> {
    let client = redis::Client::open(url)?;
    let conn =
        tokio::time::timeout(Duration::from_secs(5), ConnectionManager::new(client)).await??;
    Ok(conn)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn memory_set_get_delete_and_expiry() {
        let c = Cache::init(None).await;
        assert_eq!(c.get("k").await, None);
        c.set("k", "v", Duration::from_secs(60)).await;
        assert_eq!(c.get("k").await.as_deref(), Some("v"));
        c.delete("k").await;
        assert_eq!(c.get("k").await, None);

        c.set("short", "v", Duration::from_millis(20)).await;
        assert_eq!(c.get("short").await.as_deref(), Some("v"));
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert_eq!(c.get("short").await, None);
    }
}
