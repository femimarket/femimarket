pub mod surreal;

pub trait IdService {
    /// Reads current highest sequence ID for entity and returns the next one, 1 if not initialized
    async fn next_id(&mut self, entity_key: &str) -> Result<i64, Box<dyn std::error::Error + Send + Sync>>;

    /// Writes updated sequence ID back only after operation success
    async fn commit_id(&mut self) -> Result<(), Box<dyn std::error::Error + Send + Sync>>;
}
