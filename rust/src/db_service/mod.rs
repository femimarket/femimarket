pub mod graph;
mod postcode_csv;
mod file;

pub unsafe trait FixedNativeRecord: Copy + Send + Sync + 'static {}

#[repr(u32)]
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DbError {
    Success = 0,
    NotFound,
    Unexpected,
    BufferOverflow
}

pub trait DbService {
    /// Save a record by reference. Returns assigned numeric ID.
    async fn create_with_id<T: FixedNativeRecord>(&self, record: &T) -> Result<(), DbError>;

    /// Overwrite a record at an exact ID via O(1) memory offset arithmetic.
    async fn update_with_id<T: FixedNativeRecord>(&self, id: u64, record: &T) -> Result<(), DbError>;

    /// Zero-copy fetch pointing straight into memory (`base_ptr + id * size`).
    async fn id<'a, T: FixedNativeRecord>(&'a self, id: u64) -> Result<Option<T>, DbError>;

    /// Read up to 1000 contiguous records into a caller-provided output slice.
    async fn limit1000<'a, T: FixedNativeRecord>(
        &'a self,
        out_buffer: &mut [T; 1000],
    ) -> Result<usize, DbError>;

    /// Filter records natively using a closure predicate evaluated directly in L1 cache.
    async fn filter1000<'a, T: FixedNativeRecord, F>(
        &'a self,
        predicate: F,
        out_buffer: &mut [T; 1000],
    ) -> Result<usize, DbError>
    where
        F: Fn(&T) -> bool + Send + Sync;
}

//
// pub mod graph;
// mod postcode_csv;
//
// pub unsafe trait FixedNativeRecord: Copy + Send + Sync + 'static {}
//
// #[repr(u64)]
// #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
// pub enum LinkKind {
//     AssignTo = 0,
// }
// unsafe impl FixedNativeRecord for LinkKind {}
//
// pub trait DbService {
//     async fn create_with_id<T>(&self, content: serde_json::Value) -> Result<T, Box<dyn std::error::Error + Send + Sync>>
//     where
//         T: serde::de::DeserializeOwned + Send + Sync + 'static;
//
//     async fn update_with_id<T>(&self, content: T) -> Result<T, Box<dyn std::error::Error + Send + Sync>>
//     where
//         T: serde::Serialize + serde::de::DeserializeOwned + Clone + Send + Sync + 'static;
//
//     async fn id<T, I>(&self, id: I) -> Result<Option<T>, Box<dyn std::error::Error + Send + Sync>>
//     where
//         T: serde::de::DeserializeOwned + Send + Sync + 'static,
//         I: serde::Serialize + Send + Sync + 'static;
//
//     async fn limit1000<T>(&self) -> Result<Vec<T>, Box<dyn std::error::Error + Send + Sync>>
//     where
//         T: serde::de::DeserializeOwned + Send + Sync + 'static;
//
//     async fn filter1<T, V>(&self, field: &str, value: V) -> Result<Vec<T>, Box<dyn std::error::Error + Send + Sync>>
//     where
//         T: serde::de::DeserializeOwned + Send + Sync + 'static,
//         V: serde::Serialize + serde::de::DeserializeOwned + Send + Sync + 'static;
//
//     async fn filter2<T, V1, V2>(&self, field1: &str, value1: V1, field2: &str, value2: V2) -> Result<Vec<T>, Box<dyn std::error::Error + Send + Sync>>
//     where
//         T: serde::de::DeserializeOwned + Send + Sync + 'static,
//         V1: serde::Serialize + serde::de::DeserializeOwned + Send + Sync + 'static,
//         V2: serde::Serialize + serde::de::DeserializeOwned + Send + Sync + 'static;
//
//     async fn link_once<T>(&self, from_id: i64, link: &str, to_id: i64, content: T) -> Result<T, Box<dyn std::error::Error + Send + Sync>>
//     where
//         T: serde::Serialize + serde::de::DeserializeOwned + Clone + Send + Sync + 'static;
//
//     async fn link_again<T>(&self, from_id: i64, link: &str, to_id: i64, content: T) -> Result<T, Box<dyn std::error::Error + Send + Sync>>
//     where
//         T: serde::Serialize + serde::de::DeserializeOwned + Clone + Send + Sync + 'static;
// }
