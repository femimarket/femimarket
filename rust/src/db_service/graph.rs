// use std::sync::{Arc, Mutex};
//
// use petgraph::graph::NodeIndex;
// use petgraph::stable_graph::StableGraph;
// use petgraph::visit::EdgeRef;
// use petgraph::Directed;
// use serde::de::DeserializeOwned;
// use serde::Serialize;
// use serde_json::Value;
//
// use crate::db_service::DbService;
//
// #[derive(Clone, serde::Serialize, serde::Deserialize)]
// pub struct NodeWeight {
//     pub id: i64,
//     pub payload: Value,
// }
//
// #[derive(Clone, serde::Serialize, serde::Deserialize)]
// pub struct EdgeWeight {
//     pub id: i64,
//     pub payload: Value,
// }
//
// #[derive(Clone)]
// pub struct GraphDbService {
//     pub(crate) graph: Arc<Mutex<StableGraph<NodeWeight, EdgeWeight, Directed>>>,
//     path: String,
// }
//
// impl GraphDbService {
//     pub fn new(path: &str) -> Result<Self, std::io::Error> {
//         Ok(Self {
//             graph: Arc::new(Mutex::new(match std::fs::read_to_string(path) {
//                 Ok(saved) if saved.trim().is_empty() => StableGraph::new(),
//                 Ok(saved) => serde_json::from_str(&saved)?,
//                 Err(error) if error.kind() == std::io::ErrorKind::NotFound => StableGraph::new(),
//                 Err(error) => return Err(error),
//             })),
//             path: path.to_string(),
//         })
//     }
//
//     fn save(&self, graph: &StableGraph<NodeWeight, EdgeWeight, Directed>) -> Result<(), Box<dyn std::error::Error + Send + Sync>> {
//         Ok(std::fs::write(&self.path, serde_json::to_string(graph)?)?)
//     }
// }
//
// impl DbService for GraphDbService {
//     async fn create_with_id<T>(&self, content: Value) -> Result<T, Box<dyn std::error::Error + Send + Sync>>
//     where
//         T: DeserializeOwned + Send + Sync + 'static,
//     {
//         let record = serde_json::from_value::<T>(content.clone())?;
//         let id = content.get("id").and_then(Value::as_i64).ok_or("content has no integer id")?;
//         let mut graph = self.graph.lock().unwrap();
//         let mut next = graph.clone();
//         next.add_node(NodeWeight { id, payload: content });
//         self.save(&next)?;
//         *graph = next;
//         Ok(record)
//     }
//
//     async fn update_with_id<T>(&self, content: T) -> Result<T, Box<dyn std::error::Error + Send + Sync>>
//     where
//         T: Serialize + DeserializeOwned + Clone + Send + Sync + 'static,
//     {
//         let payload = serde_json::to_value(&content)?;
//         let id = payload.get("id").and_then(Value::as_i64).ok_or("content has no integer id")?;
//         let mut graph = self.graph.lock().unwrap();
//         let mut next = graph.clone();
//         match next.node_weight_mut(NodeIndex::new(id as usize)) {
//             Some(weight) => weight.payload = payload,
//             None => return Err(format!("no record {id}").into()),
//         }
//         self.save(&next)?;
//         *graph = next;
//         Ok(content)
//     }
//
//     async fn id<T, I>(&self, id: I) -> Result<Option<T>, Box<dyn std::error::Error + Send + Sync>>
//     where
//         T: DeserializeOwned + Send + Sync + 'static,
//         I: Serialize + Send + Sync + 'static,
//     {
//         let index = serde_json::to_value(id)?.as_i64().ok_or("id is not a number")?;
//         Ok(self
//             .graph
//             .lock()
//             .unwrap()
//             .node_weight(NodeIndex::new(index as usize))
//             .map(|weight| serde_json::from_value(weight.payload.clone()))
//             .transpose()?)
//     }
//
//     async fn limit1000<T>(&self) -> Result<Vec<T>, Box<dyn std::error::Error + Send + Sync>>
//     where
//         T: DeserializeOwned + Send + Sync + 'static,
//     {
//         Ok(self
//             .graph
//             .lock()
//             .unwrap()
//             .node_weights()
//             .filter_map(|weight| serde_json::from_value::<T>(weight.payload.clone()).ok())
//             .take(1000)
//             .collect())
//     }
//
//     async fn filter1<T, V>(&self, field: &str, value: V) -> Result<Vec<T>, Box<dyn std::error::Error + Send + Sync>>
//     where
//         T: DeserializeOwned + Send + Sync + 'static,
//         V: Serialize + DeserializeOwned + Send + Sync + 'static,
//     {
//         let value = serde_json::to_value(value)?;
//         Ok(self
//             .graph
//             .lock()
//             .unwrap()
//             .node_weights()
//             .filter(|weight| weight.payload.get(field) == Some(&value))
//             .filter_map(|weight| serde_json::from_value::<T>(weight.payload.clone()).ok())
//             .collect())
//     }
//
//     async fn filter2<T, V1, V2>(&self, field1: &str, value1: V1, field2: &str, value2: V2) -> Result<Vec<T>, Box<dyn std::error::Error + Send + Sync>>
//     where
//         T: DeserializeOwned + Send + Sync + 'static,
//         V1: Serialize + DeserializeOwned + Send + Sync + 'static,
//         V2: Serialize + DeserializeOwned + Send + Sync + 'static,
//     {
//         let value1 = serde_json::to_value(value1)?;
//         let value2 = serde_json::to_value(value2)?;
//         Ok(self
//             .graph
//             .lock()
//             .unwrap()
//             .node_weights()
//             .filter(|weight| weight.payload.get(field1) == Some(&value1) && weight.payload.get(field2) == Some(&value2))
//             .filter_map(|weight| serde_json::from_value::<T>(weight.payload.clone()).ok())
//             .collect())
//     }
//
//     async fn link_once<T>(&self, from_id: i64, link: &str, to_id: i64, content: T) -> Result<T, Box<dyn std::error::Error + Send + Sync>>
//     where
//         T: Serialize + DeserializeOwned + Clone + Send + Sync + 'static,
//     {
//         let mut payload = serde_json::to_value(&content)?;
//         payload["link"] = serde_json::json!(link);
//         let mut graph = self.graph.lock().unwrap();
//         let from_slot = NodeIndex::new(from_id as usize);
//         let to_slot = NodeIndex::new(to_id as usize);
//         if graph.node_weight(from_slot).is_none() || graph.node_weight(to_slot).is_none() {
//             return Err(format!("{link} needs records {from_id} and {to_id}").into());
//         }
//         let existing = graph
//             .edges_connecting(from_slot, to_slot)
//             .find(|edge| edge.weight().payload.get("link") == Some(&serde_json::json!(link)))
//             .map(|edge| (edge.id(), edge.weight().id));
//         let edge_id = existing.map(|(_, edge_id)| edge_id).unwrap_or(graph.edge_count() as i64);
//         payload["id"] = serde_json::json!(edge_id);
//         let record = serde_json::from_value::<T>(payload.clone())?;
//         let mut next = graph.clone();
//         match existing {
//             Some((edge_slot, _)) => next[edge_slot] = EdgeWeight { id: edge_id, payload },
//             None => {
//                 next.add_edge(from_slot, to_slot, EdgeWeight { id: edge_id, payload });
//             }
//         }
//         self.save(&next)?;
//         *graph = next;
//         Ok(record)
//     }
//
//     async fn link_again<T>(&self, from_id: i64, link: &str, to_id: i64, content: T) -> Result<T, Box<dyn std::error::Error + Send + Sync>>
//     where
//         T: Serialize + DeserializeOwned + Clone + Send + Sync + 'static,
//     {
//         let mut payload = serde_json::to_value(&content)?;
//         payload["link"] = serde_json::json!(link);
//         let mut graph = self.graph.lock().unwrap();
//         let from_slot = NodeIndex::new(from_id as usize);
//         let to_slot = NodeIndex::new(to_id as usize);
//         if graph.node_weight(from_slot).is_none() || graph.node_weight(to_slot).is_none() {
//             return Err(format!("{link} needs records {from_id} and {to_id}").into());
//         }
//         let edge_id = graph.edge_count() as i64;
//         payload["id"] = serde_json::json!(edge_id);
//         let record = serde_json::from_value::<T>(payload.clone())?;
//         let mut next = graph.clone();
//         next.add_edge(from_slot, to_slot, EdgeWeight { id: edge_id, payload });
//         self.save(&next)?;
//         *graph = next;
//         Ok(record)
//     }
// }
