//! Postgres-backed item store on the `items` table (`migrations/`).

use std::future::Future;
use std::time::Duration;

use async_trait::async_trait;
use chrono::{DateTime, Utc};
use sqlx::postgres::{PgPool, PgPoolOptions};
use sqlx::types::Json;
use sqlx::FromRow;
use uuid::Uuid;

use super::{CreateItem, Item, ItemStore, StoreError, StoreResult, UpdateItem, DEFAULT_STATUS};

const COLUMNS: &str = "id, name, description, status, metadata, created_at, updated_at";

#[derive(FromRow)]
struct Row {
    id: Uuid,
    name: String,
    description: String,
    status: String,
    metadata: Json<std::collections::HashMap<String, String>>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<Row> for Item {
    fn from(r: Row) -> Self {
        Item {
            id: r.id,
            name: r.name,
            description: r.description,
            status: r.status,
            metadata: r.metadata.0,
            created_at: r.created_at,
            updated_at: r.updated_at,
        }
    }
}

/// Postgres store. Every call is bounded by `query_timeout`.
pub struct PostgresStore {
    pool: PgPool,
    query_timeout: Duration,
}

impl PostgresStore {
    /// Connects, then applies the embedded migrations (sqlx takes its own
    /// advisory lock, so concurrent starts are safe).
    pub async fn connect(url: &str, query_timeout: Duration) -> Result<Self, sqlx::Error> {
        let pool = PgPoolOptions::new()
            .max_connections(10)
            .acquire_timeout(query_timeout)
            .connect(url)
            .await?;
        sqlx::migrate!("./migrations").run(&pool).await?;
        Ok(Self {
            pool,
            query_timeout,
        })
    }

    /// Closes the pool; call on shutdown.
    pub async fn close(&self) {
        self.pool.close().await;
    }

    async fn run<T>(&self, fut: impl Future<Output = Result<T, sqlx::Error>>) -> StoreResult<T> {
        match tokio::time::timeout(self.query_timeout, fut).await {
            Err(_) => Err(StoreError::Timeout),
            Ok(Err(sqlx::Error::PoolTimedOut)) => Err(StoreError::Timeout),
            Ok(Err(e)) => Err(StoreError::Other(e.to_string())),
            Ok(Ok(v)) => Ok(v),
        }
    }
}

/// A non-canonical or non-UUID id cannot name a row, so it is `NotFound`
/// (Postgres would reject it as a malformed uuid).
fn parse_id(id: &str) -> StoreResult<Uuid> {
    match Uuid::parse_str(id) {
        Ok(u) if u.hyphenated().to_string() == id => Ok(u),
        _ => Err(StoreError::NotFound),
    }
}

#[async_trait]
impl ItemStore for PostgresStore {
    async fn list(&self) -> StoreResult<Vec<Item>> {
        let sql = format!("SELECT {COLUMNS} FROM items ORDER BY created_at, id");
        let rows: Vec<Row> = self.run(sqlx::query_as(&sql).fetch_all(&self.pool)).await?;
        Ok(rows.into_iter().map(Item::from).collect())
    }

    async fn get(&self, id: &str) -> StoreResult<Item> {
        let id = parse_id(id)?;
        let sql = format!("SELECT {COLUMNS} FROM items WHERE id = $1");
        let row: Option<Row> = self
            .run(sqlx::query_as(&sql).bind(id).fetch_optional(&self.pool))
            .await?;
        row.map(Item::from).ok_or(StoreError::NotFound)
    }

    async fn create(&self, req: CreateItem) -> StoreResult<Item> {
        let status = match req.status {
            Some(s) if !s.is_empty() => s,
            _ => DEFAULT_STATUS.to_string(),
        };
        let sql = format!(
            "INSERT INTO items (id, name, description, status, metadata) \
             VALUES ($1, $2, $3, $4, $5) RETURNING {COLUMNS}"
        );
        let row: Row = self
            .run(
                sqlx::query_as(&sql)
                    .bind(Uuid::new_v4())
                    .bind(req.name)
                    .bind(req.description.unwrap_or_default())
                    .bind(status)
                    .bind(Json(req.metadata.unwrap_or_default()))
                    .fetch_one(&self.pool),
            )
            .await?;
        Ok(row.into())
    }

    async fn update(&self, id: &str, req: UpdateItem) -> StoreResult<Item> {
        let id = parse_id(id)?;
        // A NULL bind keeps the current value through COALESCE.
        let sql = format!(
            "UPDATE items SET \
               name = COALESCE($2, name), \
               description = COALESCE($3, description), \
               status = COALESCE($4, status), \
               metadata = COALESCE($5::jsonb, metadata), \
               updated_at = now() \
             WHERE id = $1 RETURNING {COLUMNS}"
        );
        let row: Option<Row> = self
            .run(
                sqlx::query_as(&sql)
                    .bind(id)
                    .bind(req.name)
                    .bind(req.description)
                    .bind(req.status)
                    .bind(req.metadata.map(Json))
                    .fetch_optional(&self.pool),
            )
            .await?;
        row.map(Item::from).ok_or(StoreError::NotFound)
    }

    async fn delete(&self, id: &str) -> StoreResult<()> {
        let id = parse_id(id)?;
        let res = self
            .run(
                sqlx::query("DELETE FROM items WHERE id = $1")
                    .bind(id)
                    .execute(&self.pool),
            )
            .await?;
        if res.rows_affected() == 0 {
            return Err(StoreError::NotFound);
        }
        Ok(())
    }

    async fn ping(&self) -> StoreResult<()> {
        self.run(sqlx::query("SELECT 1").execute(&self.pool))
            .await
            .map(|_| ())
    }

    fn is_database(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    const TIMEOUT: Duration = Duration::from_secs(5);

    /// Connects to `TEST_DATABASE_URL` with an empty `items` table, or
    /// returns `None` (test passes early) when it is unset.
    async fn store() -> Option<PostgresStore> {
        let url = std::env::var("TEST_DATABASE_URL").ok()?;
        let s = PostgresStore::connect(&url, TIMEOUT).await.unwrap();
        sqlx::query("TRUNCATE items")
            .execute(&s.pool)
            .await
            .unwrap();
        Some(s)
    }

    fn create(name: &str) -> CreateItem {
        CreateItem {
            name: name.into(),
            ..Default::default()
        }
    }

    // Tests share one database, so they serialize on this lock.
    static LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

    #[tokio::test]
    async fn pg_crud_roundtrip() {
        let _g = LOCK.lock().await;
        let Some(s) = store().await else { return };
        let md = HashMap::from([("k".to_string(), "v".to_string())]);
        let created = s
            .create(CreateItem {
                name: "a".into(),
                description: Some("d".into()),
                status: None,
                metadata: Some(md.clone()),
            })
            .await
            .unwrap();
        assert_eq!(created.status, DEFAULT_STATUS);
        assert_eq!(created.metadata, md);
        let id = created.id.to_string();
        assert_eq!(s.get(&id).await.unwrap(), created);

        let updated = s
            .update(
                &id,
                UpdateItem {
                    name: Some("b".into()),
                    status: Some("done".into()),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        assert_eq!(updated.name, "b");
        assert_eq!(updated.status, "done");
        assert_eq!(updated.description, "d");
        assert!(updated.updated_at >= created.updated_at);

        s.delete(&id).await.unwrap();
        assert_eq!(s.get(&id).await, Err(StoreError::NotFound));
        assert_eq!(s.delete(&id).await, Err(StoreError::NotFound));
    }

    #[tokio::test]
    async fn pg_list_oldest_first() {
        let _g = LOCK.lock().await;
        let Some(s) = store().await else { return };
        assert!(s.list().await.unwrap().is_empty());
        for n in ["one", "two", "three"] {
            s.create(create(n)).await.unwrap();
        }
        let names: Vec<String> = s
            .list()
            .await
            .unwrap()
            .into_iter()
            .map(|i| i.name)
            .collect();
        assert_eq!(names, ["one", "two", "three"]);
    }

    #[tokio::test]
    async fn pg_non_uuid_id_is_not_found() {
        let _g = LOCK.lock().await;
        let Some(s) = store().await else { return };
        let up = UpdateItem::default();
        assert_eq!(s.get("abc").await, Err(StoreError::NotFound));
        assert_eq!(s.update("abc", up).await, Err(StoreError::NotFound));
        assert_eq!(s.delete("abc").await, Err(StoreError::NotFound));
    }

    #[tokio::test]
    async fn pg_update_keeps_metadata_when_absent() {
        let _g = LOCK.lock().await;
        let Some(s) = store().await else { return };
        let md = HashMap::from([("k".to_string(), "v".to_string())]);
        let created = s
            .create(CreateItem {
                name: "a".into(),
                metadata: Some(md.clone()),
                ..Default::default()
            })
            .await
            .unwrap();
        let id = created.id.to_string();
        let u = s
            .update(
                &id,
                UpdateItem {
                    name: Some("b".into()),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        assert_eq!(u.metadata, md);
        let u = s
            .update(
                &id,
                UpdateItem {
                    metadata: Some(HashMap::new()),
                    ..Default::default()
                },
            )
            .await
            .unwrap();
        assert!(u.metadata.is_empty());
    }

    #[tokio::test]
    async fn pg_ping_ok() {
        let _g = LOCK.lock().await;
        let Some(s) = store().await else { return };
        assert!(s.is_database());
        s.ping().await.unwrap();
    }

    #[tokio::test]
    async fn pg_migrations_idempotent() {
        let _g = LOCK.lock().await;
        let Some(first) = store().await else { return };
        let url = std::env::var("TEST_DATABASE_URL").unwrap();
        let second = PostgresStore::connect(&url, TIMEOUT).await.unwrap();
        second.ping().await.unwrap();
        first.ping().await.unwrap();
    }
}
