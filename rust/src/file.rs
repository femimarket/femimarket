use std::convert::Infallible;
use std::mem;
use std::path::PathBuf;
use tokio::fs::{File, OpenOptions};
use tokio::io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt, SeekFrom};
use tokio::sync::Mutex;
use crate::db_service::{DbError, DbService, FixedNativeRecord};
use crate::id_service::{IdService, NextId};

// 3. FileDbService Struct (Holds Async File Handle)
pub struct FileDbService {
    file: Mutex<File>,
    current_id: Mutex<u64>,
    kind: u8,
}

impl FileDbService {
    pub async fn new<T: FixedNativeRecord>(file_path: &str, kind:u8) -> Result<Self, std::io::Error> {
        let path = PathBuf::from(file_path);
        if let Some(parent) = path.parent() {
            if !parent.exists() && !parent.as_os_str().is_empty() {
                tokio::fs::create_dir_all(parent).await?;
            }
        }

        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .open(path)
            .await?;

        // Calculate initial record offset using T's stride
        let stride = mem::size_of::<T>() as u64;
        let file_len = file.seek(SeekFrom::End(0)).await?;
        let current_id = if stride == 0 { 0 } else { file_len / stride };

        Ok(Self {
            file: Mutex::new(file),
            current_id: Mutex::new(current_id),
            kind,
        })
    }
}

// 4. Trait Implementation
impl DbService for FileDbService {
    /// Async O(1) Stride Write: Seeks asynchronously to `id * size_of::<T>()`
    /// and writes the raw byte slice directly from stack memory.
    async fn create_with_id<T: FixedNativeRecord>(&self, record: &T) -> Result<(), DbError> {
        let mut file = self.file.lock().await;

        let stride = mem::size_of::<T>() as u64;
        if stride == 0 {
            return Err(DbError::Unexpected);
        }

        // Seek to end of file to determine next available slot index
        let file_len = file.seek(SeekFrom::End(0)).await.map_err(|_| DbError::Unexpected)?;
        let assigned_id = file_len / stride;

        // Zero-copy raw byte cast from stack reference — 0 Serde, 0 JSON
        let bytes = unsafe {
            std::slice::from_raw_parts((record as *const T) as *const u8, mem::size_of::<T>())
        };

        file.write_all(bytes).await.map_err(|_| DbError::Unexpected)?;
        file.flush().await.map_err(|_| DbError::Unexpected)?;

        Ok(())
    }

    async fn update_with_id<T: FixedNativeRecord>(&self, id:u64, record: &T) -> Result<(), DbError> {
        let mut file = self.file.lock().await;

        let stride = mem::size_of::<T>() as u64;
        let offset = id * stride;

        // Safety guard: Ensure slot `id` exists before overwriting
        let file_len = file.seek(SeekFrom::End(0)).await.map_err(|_| DbError::Unexpected)?;
        if offset + stride > file_len {
            return Err(DbError::NotFound);
        }

        file.seek(SeekFrom::Start(offset)).await.map_err(|_| DbError::Unexpected)?;

        let bytes = unsafe {
            std::slice::from_raw_parts((record as *const T) as *const u8, mem::size_of::<T>())
        };

        file.write_all(bytes).await.map_err(|_| DbError::Unexpected)?;
        file.flush().await.map_err(|_| DbError::Unexpected)?;

        Ok(())
    }

    /// Async Fetch by ID: Seeks to `id * size_of::<T>()` and copies raw bytes
    /// into a value on the stack.
    async fn id<'a, T: FixedNativeRecord>(&'a self, id: u64) -> Result<Option<T>, DbError> {
        let mut file = self.file.lock().await;

        let stride = mem::size_of::<T>() as u64;
        let offset = id * stride;

        let file_len = file.seek(SeekFrom::End(0)).await.map_err(|_| DbError::Unexpected)?;
        if offset + stride > file_len {
            return Ok(None);
        }

        file.seek(SeekFrom::Start(offset)).await.map_err(|_| DbError::Unexpected)?;

        // Uninitialized stack memory target for zero-allocation copy
        let mut record = mem::MaybeUninit::<T>::uninit();
        let bytes = unsafe {
            std::slice::from_raw_parts_mut(record.as_mut_ptr() as *mut u8, mem::size_of::<T>())
        };

        file.read_exact(bytes).await.map_err(|_| DbError::Unexpected)?;

        Ok(Some(unsafe { record.assume_init() }))
    }

    /// Async Contiguous Scan: Reads up to 1000 records straight into caller's buffer.
    async fn limit1000<'a, T: FixedNativeRecord>(
        &'a self,
        out_buffer: &mut [std::mem::MaybeUninit<T>; 1000],
    ) -> Result<usize, DbError> {
        let mut file = self.file.lock().await;
        let stride = mem::size_of::<T>();

        // 1. Check physical file bounds
        let file_len = file.seek(SeekFrom::End(0)).await.map_err(|_| DbError::Unexpected)? as usize;
        let total_records = file_len / stride;

        // 2. Clamp target count to min(1000, available records)
        let records_to_read = 1000.min(total_records);
        if records_to_read == 0 {
            return Ok(0);
        }

        file.seek(SeekFrom::Start(0)).await.map_err(|_| DbError::Unexpected)?;

        // 3. Slice the destination buffer down to exact byte size available
        let target_bytes = records_to_read * stride;
        let raw_buffer = unsafe {
            std::slice::from_raw_parts_mut(out_buffer.as_mut_ptr() as *mut u8, target_bytes)
        };

        // 4. Read exact available records without EOF error
        file.read_exact(raw_buffer).await.map_err(|_| DbError::Unexpected)?;

        Ok(records_to_read)
    }

    /// Async Cache-Line Filter: Sweeps binary file asynchronously and evaluates closure.
    async fn filter1000<'a, T: FixedNativeRecord, F>(
        &'a self,
        predicate: F,
        out_buffer: &mut [std::mem::MaybeUninit<T>; 1000],
    ) -> Result<usize, DbError>
    where
        F: Fn(&T) -> bool + Send + Sync,
    {
        let mut file = self.file.lock().await;
        let stride = mem::size_of::<T>();
        let file_len = file.seek(SeekFrom::End(0)).await.map_err(|_| DbError::Unexpected)? as usize;
        file.seek(SeekFrom::Start(0)).await.map_err(|_| DbError::Unexpected)?;

        let records_per_chunk = ((1 << 20) / stride).max(1);
        let mut chunk = vec![0u8; records_per_chunk * stride];
        let mut remaining = file_len / stride;
        let mut count = 0;

        while remaining > 0 && count < 1000 {
            let records = records_per_chunk.min(remaining);
            file.read_exact(&mut chunk[..records * stride]).await.map_err(|_| DbError::Unexpected)?;
            remaining -= records;
            for bytes in chunk[..records * stride].chunks_exact(stride) {
                let record = unsafe { std::ptr::read_unaligned(bytes.as_ptr() as *const T) };
                if predicate(&record) {
                    out_buffer[count].write(record);
                    count += 1;
                    if count == 1000 {
                        break;
                    }
                }
            }
        }

        Ok(count)
    }
}

impl IdService for FileDbService {
    type Error = Infallible;

    async fn next_id(&self) -> NextId<'_> {
        NextId::new(self.current_id.lock().await)
    }
}