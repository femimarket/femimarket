use std::ops::Range;
use std::os::unix::fs::FileExt;

use serde::de::DeserializeOwned;
use serde::Serialize;

use crate::db_service::DbService;

const ID: Range<usize> = 0..10;
const COUNTRY: Range<usize> = 10..12;
const LAT: Range<usize> = 12..22;
const LONG: Range<usize> = 22..33;
const WIDTH: usize = 34;

#[derive(Clone)]
pub struct PostcodeCsvDbService {
    path: String,
}

impl PostcodeCsvDbService {
    pub fn new(path: &str) -> Self {
        Self { path: path.to_string() }
    }
}

impl DbService for PostcodeCsvDbService {
    async fn create_with_id<T>(&self, _content: serde_json::Value) -> Result<T, Box<dyn std::error::Error + Send + Sync>>
    where
        T: DeserializeOwned + Send + Sync + 'static,
    {
        unimplemented!()
    }

    async fn update_with_id<T>(&self, _content: T) -> Result<T, Box<dyn std::error::Error + Send + Sync>>
    where
        T: Serialize + DeserializeOwned + Clone + Send + Sync + 'static,
    {
        unimplemented!()
    }

    async fn id<T, I>(&self, _id: I) -> Result<Option<T>, Box<dyn std::error::Error + Send + Sync>>
    where
        T: DeserializeOwned + Send + Sync + 'static,
        I: Serialize + Send + Sync + 'static,
    {
        unimplemented!()
    }

    async fn limit1000<T>(&self) -> Result<Vec<T>, Box<dyn std::error::Error + Send + Sync>>
    where
        T: DeserializeOwned + Send + Sync + 'static,
    {
        unimplemented!()
    }

    async fn filter1<T, V>(&self, _field: &str, _value: V) -> Result<Vec<T>, Box<dyn std::error::Error + Send + Sync>>
    where
        T: DeserializeOwned + Send + Sync + 'static,
        V: Serialize + DeserializeOwned + Send + Sync + 'static,
    {
        unimplemented!()
    }

    async fn filter2<T, V1, V2>(&self, field1: &str, value1: V1, field2: &str, value2: V2) -> Result<Vec<T>, Box<dyn std::error::Error + Send + Sync>>
    where
        T: DeserializeOwned + Send + Sync + 'static,
        V1: Serialize + DeserializeOwned + Send + Sync + 'static,
        V2: Serialize + DeserializeOwned + Send + Sync + 'static,
    {
        let text = |value: serde_json::Value| match value {
            serde_json::Value::String(text) => text,
            other => other.to_string(),
        };
        let range = |field: &str| match field {
            "id" => Ok(ID),
            "country" => Ok(COUNTRY),
            "lat" => Ok(LAT),
            "long" => Ok(LONG),
            other => Err(format!("{} has no {other} field", self.path)),
        };
        let (range1, range2) = (range(field1)?, range(field2)?);
        let key1 = format!("{:<width$}", text(serde_json::to_value(value1)?), width = range1.len());
        let key2 = format!("{:<width$}", text(serde_json::to_value(value2)?), width = range2.len());
        let file = std::fs::File::open(&self.path)?;
        let (mut low, mut high) = (0u64, file.metadata()?.len() / WIDTH as u64);
        let mut record = [0u8; WIDTH];
        let found = loop {
            if low >= high {
                break None;
            }
            let middle = (low + high) / 2;
            file.read_exact_at(&mut record, middle * WIDTH as u64)?;
            match (&record[range1.clone()], &record[range2.clone()]).cmp(&(key1.as_bytes(), key2.as_bytes())) {
                std::cmp::Ordering::Equal => break Some(record),
                std::cmp::Ordering::Less => low = middle + 1,
                std::cmp::Ordering::Greater => high = middle,
            }
        };
        found
            .map(|record| {
                let field = |range: Range<usize>| std::str::from_utf8(&record[range]).map(str::trim);
                Ok(serde_json::from_value::<T>(serde_json::json!({
                    "id": field(ID)?,
                    "country": field(COUNTRY)?,
                    "geom": { "lat": field(LAT)?.parse::<f64>()?, "long": field(LONG)?.parse::<f64>()? },
                }))?)
            })
            .into_iter()
            .collect()
    }

    async fn link_once<T>(&self, _from_id: i64, _link: &str, _to_id: i64, _content: T) -> Result<T, Box<dyn std::error::Error + Send + Sync>>
    where
        T: Serialize + DeserializeOwned + Clone + Send + Sync + 'static,
    {
        unimplemented!()
    }

    async fn link_again<T>(&self, _from_id: i64, _link: &str, _to_id: i64, _content: T) -> Result<T, Box<dyn std::error::Error + Send + Sync>>
    where
        T: Serialize + DeserializeOwned + Clone + Send + Sync + 'static,
    {
        unimplemented!()
    }
}
