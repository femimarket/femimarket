use std::sync::{Arc, Mutex};

use petgraph::Directed;
use petgraph::stable_graph::StableGraph;
use serde::de::IgnoredAny;

use crate::id_service::IdService;

#[derive(Clone)]
pub struct GraphIdService {
    graph: Arc<Mutex<StableGraph<(), (), Directed>>>,
    lock: Arc<tokio::sync::Mutex<()>>,
    guard: Option<Arc<tokio::sync::OwnedMutexGuard<()>>>,
}

impl GraphIdService {
    pub fn new(path: &str, lock: Arc<tokio::sync::Mutex<()>>) -> Result<Self, std::io::Error> {
        Ok(Self {
            graph: Arc::new(Mutex::new(
                serde_json::from_str::<StableGraph<IgnoredAny, IgnoredAny, Directed>>(
                    &std::fs::read_to_string(path)?,
                )?
                .map(|_, _| (), |_, _| ()),
            )),
            lock,
            guard: None,
        })
    }
}

impl IdService for GraphIdService {
    async fn next_id(&mut self) -> Result<i64, Box<dyn std::error::Error + Send + Sync>> {
        self.guard = Some(Arc::new(self.lock.clone().lock_owned().await));
        Ok(self.graph.lock().unwrap().node_count() as i64)
    }

    async fn commit_id(&mut self) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
        self.graph.lock().unwrap().add_node(());
        self.guard = None;
        Ok(())
    }
}
