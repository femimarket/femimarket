#[tokio::test]
async fn list() {
    let db = surrealdb::engine::any::connect(std::env::var("SURREALDB_URL").unwrap()).await.unwrap();
    db.use_ns(std::env::var("SURREALDB_NAMESPACE").unwrap()).use_db(std::env::var("SURREALDB_DATABASE").unwrap()).await.unwrap();
    super::handle::list(&db_service::surreal::SurrealDbService::new(db), crate::users::get::UserGetQuery { id: None }).await.unwrap();
}
