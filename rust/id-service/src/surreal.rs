use crate::IdService;

#[derive(serde::Serialize, serde::Deserialize)]
struct Entity {
    sequence_id: i64,
}

pub struct SurrealIdService {
    db: surrealdb::Surreal<surrealdb::engine::any::Any>,
    lock: std::sync::Arc<tokio::sync::Mutex<()>>,
    guard: Option<tokio::sync::OwnedMutexGuard<()>>,
    entity_key: Option<String>,
    id: Option<i64>,
}

impl SurrealIdService {
    pub fn new(db: surrealdb::Surreal<surrealdb::engine::any::Any>, lock: std::sync::Arc<tokio::sync::Mutex<()>>) -> Self {
        Self { db, lock, guard: None, entity_key: None, id: None }
    }
}

impl IdService for SurrealIdService {
    async fn next_id(&mut self, entity_key: &str) -> Result<i64, Box<dyn std::error::Error + Send + Sync>> {
        self.guard = Some(self.lock.clone().lock_owned().await);
        let id = self
            .db
            .select::<Option<surrealdb::types::SerdeWrapper<Entity>>>(("id", entity_key))
            .await?
            .map_or(0, |entity| entity.0.sequence_id)
            + 1;
        self.entity_key = Some(entity_key.to_string());
        self.id = Some(id);
        Ok(id)
    }

    async fn commit_id(self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.db
            .upsert::<Option<surrealdb::types::SerdeWrapper<Entity>>>(("id", self.entity_key.ok_or("commit_id called before next_id")?))
            .content(surrealdb::types::SerdeWrapper(Entity { sequence_id: self.id.ok_or("commit_id called before next_id")? }))
            .await?;
        Ok(())
    }
}
