use crate::DbService;

#[derive(Clone)]
pub struct SurrealDbService {
    db: surrealdb::Surreal<surrealdb::engine::any::Any>,
}

impl SurrealDbService {
    pub fn new(db: surrealdb::Surreal<surrealdb::engine::any::Any>) -> Self {
        Self { db }
    }
}

impl DbService for SurrealDbService {
    async fn create_with_id<T>(&self, table: &str, content: T) -> Result<T, Box<dyn std::error::Error + Send + Sync>>
    where
        T: serde::Serialize + serde::de::DeserializeOwned + Clone + 'static,
    {
        let id = serde_json::to_value(&content)?
            .get("id")
            .and_then(serde_json::Value::as_i64)
            .ok_or_else(|| format!("{table} content has no integer id"))?;
        self.db
            .create::<Option<surrealdb::types::Value>>((table, id))
            .content(surrealdb::types::SerdeWrapper(content.clone()))
            .await?;
        Ok(content)
    }

    async fn update_with_id<T>(&self, table: &str, content: T) -> Result<T, Box<dyn std::error::Error + Send + Sync>>
    where
        T: serde::Serialize + serde::de::DeserializeOwned + Clone + 'static,
    {
        let id = serde_json::to_value(&content)?
            .get("id")
            .and_then(serde_json::Value::as_i64)
            .ok_or_else(|| format!("{table} content has no integer id"))?;
        self.db
            .update::<Option<surrealdb::types::Value>>((table, id))
            .content(surrealdb::types::SerdeWrapper(content.clone()))
            .await?;
        Ok(content)
    }

    async fn id<T>(&self, table: &str, id: i64) -> Result<Option<T>, Box<dyn std::error::Error + Send + Sync>>
    where
        T: serde::de::DeserializeOwned,
    {
        match self
            .db
            .query("SELECT *, id.id() AS id FROM type::record($table, $id)")
            .bind(("table", table.to_string()))
            .bind(("id", id))
            .await?
            .take::<Option<surrealdb::types::Value>>(0)
        {
            Ok(value) => Ok(value.map(T::deserialize).transpose()?),
            Err(error) if matches!(error.details(), surrealdb::types::ErrorDetails::NotFound(Some(surrealdb::types::NotFoundError::Table { .. }))) => Ok(None),
            Err(error) => Err(error.into()),
        }
    }

    async fn limit1000<T>(&self, table: &str) -> Result<Vec<T>, Box<dyn std::error::Error + Send + Sync>>
    where
        T: serde::de::DeserializeOwned,
    {
        match self
            .db
            .query("SELECT *, id.id() AS id FROM type::table($table) LIMIT 1000")
            .bind(("table", table.to_string()))
            .await?
            .take::<Vec<surrealdb::types::Value>>(0)
        {
            Ok(values) => Ok(values.into_iter().map(T::deserialize).collect::<Result<Vec<_>, _>>()?),
            Err(error) if matches!(error.details(), surrealdb::types::ErrorDetails::NotFound(Some(surrealdb::types::NotFoundError::Table { .. }))) => Ok(Vec::new()),
            Err(error) => Err(error.into()),
        }
    }

    async fn filter1<T, V>(&self, table: &str, field: &str, value: V) -> Result<Vec<T>, Box<dyn std::error::Error + Send + Sync>>
    where
        T: serde::de::DeserializeOwned,
        V: serde::Serialize + serde::de::DeserializeOwned + 'static,
    {
        match self
            .db
            .query("SELECT *, id.id() AS id FROM type::table($table) WHERE type::field($field) = $value")
            .bind(("table", table.to_string()))
            .bind(("field", field.to_string()))
            .bind(("value", surrealdb::types::SerdeWrapper(value)))
            .await?
            .take::<Vec<surrealdb::types::Value>>(0)
        {
            Ok(values) => Ok(values.into_iter().map(T::deserialize).collect::<Result<Vec<_>, _>>()?),
            Err(error) if matches!(error.details(), surrealdb::types::ErrorDetails::NotFound(Some(surrealdb::types::NotFoundError::Table { .. }))) => Ok(Vec::new()),
            Err(error) => Err(error.into()),
        }
    }

    async fn filter2<T, V1, V2>(&self, table: &str, field1: &str, value1: V1, field2: &str, value2: V2) -> Result<Vec<T>, Box<dyn std::error::Error + Send + Sync>>
    where
        T: serde::de::DeserializeOwned,
        V1: serde::Serialize + serde::de::DeserializeOwned + 'static,
        V2: serde::Serialize + serde::de::DeserializeOwned + 'static,
    {
        match self
            .db
            .query("SELECT *, id.id() AS id FROM type::table($table) WHERE type::field($field1) = $value1 AND type::field($field2) = $value2")
            .bind(("table", table.to_string()))
            .bind(("field1", field1.to_string()))
            .bind(("value1", surrealdb::types::SerdeWrapper(value1)))
            .bind(("field2", field2.to_string()))
            .bind(("value2", surrealdb::types::SerdeWrapper(value2)))
            .await?
            .take::<Vec<surrealdb::types::Value>>(0)
        {
            Ok(values) => Ok(values.into_iter().map(T::deserialize).collect::<Result<Vec<_>, _>>()?),
            Err(error) if matches!(error.details(), surrealdb::types::ErrorDetails::NotFound(Some(surrealdb::types::NotFoundError::Table { .. }))) => Ok(Vec::new()),
            Err(error) => Err(error.into()),
        }
    }

    async fn link<T>(&self, from_table: &str, from_id: i64, link: &str, to_table: &str, to_id: i64, content: T) -> Result<T, Box<dyn std::error::Error + Send + Sync>>
    where
        T: serde::Serialize + serde::de::DeserializeOwned + Clone + 'static,
    {
        let id = serde_json::to_value(&content)?
            .get("id")
            .and_then(serde_json::Value::as_i64)
            .ok_or_else(|| format!("{link} content has no integer id"))?;
        self.db
            .query("RELATE OR UPDATE (type::record($from_table, $from_id))->(type::record($link, $id))->(type::record($to_table, $to_id)) CONTENT $content")
            .bind(("from_table", from_table.to_string()))
            .bind(("from_id", from_id))
            .bind(("link", link.to_string()))
            .bind(("id", id))
            .bind(("to_table", to_table.to_string()))
            .bind(("to_id", to_id))
            .bind(("content", surrealdb::types::SerdeWrapper(content.clone())))
            .await?
            .check()?;
        Ok(content)
    }
}
