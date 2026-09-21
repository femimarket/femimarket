#[tokio::test]
async fn list() {
    super::handle::list(&db_service::graph::GraphDbService::new(std::env::var("DATABASE_PATH").unwrap().as_str()).unwrap(), crate::users::get::UserGetQuery { id: None }).await.unwrap();
}
