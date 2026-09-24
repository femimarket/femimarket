
pub trait IdService {
    type Error: std::error::Error + Send + Sync + 'static;
    /// Reads current highest sequence ID for entity and returns the next one, 1 if not initialized
    async fn next_id(&self) -> NextId<'_>;
}

pub struct NextId<'a> {
    id: tokio::sync::MutexGuard<'a, u64>,
}

impl<'a> NextId<'a> {
    pub fn new(current_id: tokio::sync::MutexGuard<'a, u64>) -> Self {
        Self { id: current_id }
    }

    pub fn id(&self) -> u64 {
        *self.id
    }

    pub fn commit(mut self) {
        *self.id += 1;
    }
}