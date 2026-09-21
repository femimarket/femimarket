pub mod graph;

pub trait DbService {
    async fn create_with_id<T>(&self, content: serde_json::Value) -> Result<T, Box<dyn std::error::Error + Send + Sync>>
    where
        T: serde::de::DeserializeOwned + Send + Sync + 'static;

    async fn update_with_id<T>(&self, content: T) -> Result<T, Box<dyn std::error::Error + Send + Sync>>
    where
        T: serde::Serialize + serde::de::DeserializeOwned + Clone + Send + Sync + 'static;

    async fn id<T>(&self, id: i64) -> Result<Option<T>, Box<dyn std::error::Error + Send + Sync>>
    where
        T: serde::de::DeserializeOwned + Send + Sync + 'static;

    async fn limit1000<T>(&self) -> Result<Vec<T>, Box<dyn std::error::Error + Send + Sync>>
    where
        T: serde::de::DeserializeOwned + Send + Sync + 'static;

    async fn filter1<T, V>(&self, field: &str, value: V) -> Result<Vec<T>, Box<dyn std::error::Error + Send + Sync>>
    where
        T: serde::de::DeserializeOwned + Send + Sync + 'static,
        V: serde::Serialize + serde::de::DeserializeOwned + Send + Sync + 'static;

    async fn filter2<T, V1, V2>(&self, field1: &str, value1: V1, field2: &str, value2: V2) -> Result<Vec<T>, Box<dyn std::error::Error + Send + Sync>>
    where
        T: serde::de::DeserializeOwned + Send + Sync + 'static,
        V1: serde::Serialize + serde::de::DeserializeOwned + Send + Sync + 'static,
        V2: serde::Serialize + serde::de::DeserializeOwned + Send + Sync + 'static;

    async fn link_once<T>(&self, from_id: i64, link: &str, to_id: i64, content: T) -> Result<T, Box<dyn std::error::Error + Send + Sync>>
    where
        T: serde::Serialize + serde::de::DeserializeOwned + Clone + Send + Sync + 'static;

    async fn link_again<T>(&self, from_id: i64, link: &str, to_id: i64, content: T) -> Result<T, Box<dyn std::error::Error + Send + Sync>>
    where
        T: serde::Serialize + serde::de::DeserializeOwned + Clone + Send + Sync + 'static;
}
