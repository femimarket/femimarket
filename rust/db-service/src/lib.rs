pub mod surreal;
mod graph;

pub trait DbService {
    async fn create_with_id<T>(&self, table: &str, content: T) -> Result<T, Box<dyn std::error::Error + Send + Sync>>
    where
        T: serde::Serialize + serde::de::DeserializeOwned + Clone + 'static;

    async fn update_with_id<T>(&self, table: &str, content: T) -> Result<T, Box<dyn std::error::Error + Send + Sync>>
    where
        T: serde::Serialize + serde::de::DeserializeOwned + Clone + 'static;

    async fn id<T>(&self, table: &str, id: i64) -> Result<Option<T>, Box<dyn std::error::Error + Send + Sync>>
    where
        T: serde::de::DeserializeOwned;

    async fn limit1000<T>(&self, table: &str) -> Result<Vec<T>, Box<dyn std::error::Error + Send + Sync>>
    where
        T: serde::de::DeserializeOwned;

    async fn filter1<T, V>(&self, table: &str, field: &str, value: V) -> Result<Vec<T>, Box<dyn std::error::Error + Send + Sync>>
    where
        T: serde::de::DeserializeOwned,
        V: serde::Serialize + serde::de::DeserializeOwned + 'static;

    async fn filter2<T, V1, V2>(&self, table: &str, field1: &str, value1: V1, field2: &str, value2: V2) -> Result<Vec<T>, Box<dyn std::error::Error + Send + Sync>>
    where
        T: serde::de::DeserializeOwned,
        V1: serde::Serialize + serde::de::DeserializeOwned + 'static,
        V2: serde::Serialize + serde::de::DeserializeOwned + 'static;

    async fn link<T>(&self, from_table: &str, from_id: i64, link: &str, to_table: &str, to_id: i64, content: T) -> Result<T, Box<dyn std::error::Error + Send + Sync>>
    where
        T: serde::Serialize + serde::de::DeserializeOwned + Clone + 'static;
}
