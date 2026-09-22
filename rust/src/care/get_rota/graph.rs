use petgraph::visit::{EdgeRef, IntoEdgeReferences};

use super::CareGetRota;
use crate::care::assigned_to::AssignedTo;
use crate::care::shifts::Shift;
use crate::db_service::graph::GraphDbService;
use crate::edges::Edge;
use crate::user::User;

impl GraphDbService {
    pub(crate) async fn get_rota(&self, company_id: i64) -> Result<Vec<CareGetRota>, Box<dyn std::error::Error + Send + Sync>> {
        let graph = self.graph.lock().unwrap();
        graph
            .edge_references()
            .filter(|edge| edge.weight().payload.get("link") == Some(&serde_json::json!(Edge::AssignedTo)))
            .map(|edge| Ok::<_, serde_json::Error>((edge, serde_json::from_value::<Shift>(graph[edge.target()].payload.clone())?)))
            .filter(|found| found.as_ref().map_or(true, |(_, shift)| shift.company_id == company_id))
            .map(|found| {
                let (edge, shift) = found?;
                Ok(CareGetRota {
                    user: User { password: None, ..serde_json::from_value::<User>(graph[edge.source()].payload.clone())? },
                    assigned_to: serde_json::from_value::<AssignedTo>(edge.weight().payload.clone())?,
                    shift,
                })
            })
            .collect()
    }
}
