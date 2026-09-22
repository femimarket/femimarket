#[tokio::test]
async fn list_users() {
    super::handle::list_users(&crate::db_service::graph::GraphDbService::new(std::env::var("DATABASE_PATH").unwrap().as_str()).unwrap(), crate::user::UserQuery { id: None }).await.unwrap();
}
