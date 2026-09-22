use super::CareGetRota;
use crate::db_service::graph::GraphDbService;

pub(crate) async fn get_rota(db_service: &GraphDbService, company_id: i64) -> Result<Vec<CareGetRota>, Box<dyn std::error::Error + Send + Sync>> {
    db_service.get_rota(company_id).await
}
