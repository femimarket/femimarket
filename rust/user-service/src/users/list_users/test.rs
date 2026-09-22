#[tokio::test]
async fn list_users() {
    super::handle::list_users(&db_service::graph::GraphDbService::new(std::env::var("DATABASE_PATH").unwrap().as_str()).unwrap(), crate::users::UserQuery { id: None }).await.unwrap();
}
