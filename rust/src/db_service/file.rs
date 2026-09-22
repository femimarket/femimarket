use std::mem;
use std::path::PathBuf;
use std::sync::Arc;
use tokio::fs::{File, OpenOptions};
use tokio::io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt, SeekFrom};
use tokio::sync::Mutex;
use crate::db_service::{DbError, DbService, FixedNativeRecord};


// 3. FileDbService Struct (Holds Async File Handle)
pub struct FileDbService {
    file: Mutex<File>,
}

impl FileDbService {
    pub async fn new(file_path: &str) -> Result<Self, std::io::Error> {
        let path = PathBuf::from(file_path);
        if let Some(parent) = path.parent() {
            if !parent.exists() && !parent.as_os_str().is_empty() {
                tokio::fs::create_dir_all(parent).await?;
            }
        }

        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .open(path)
            .await?;

        Ok(Self {
            file: Mutex::new(file),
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
        out_buffer: &mut [T; 1000],
    ) -> Result<usize, DbError> {
        let mut file = self.file.lock().await;
        let record_len = mem::size_of::<T>();

        file.seek(SeekFrom::Start(0)).await.map_err(|_| DbError::Unexpected)?;

        // Total byte size of 1000 fixed-stride records
        let target_bytes = 1000 * record_len;

        // Direct byte cast over the caller's stack array
        let raw_buffer = unsafe {
            std::slice::from_raw_parts_mut(out_buffer.as_mut_ptr() as *mut u8, target_bytes)
        };

        // Read EXACTLY 1000 records straight into out_buffer
        file.read_exact(raw_buffer).await.map_err(|_| DbError::Unexpected)?;

        Ok(1000)
    }

    /// Async Cache-Line Filter: Sweeps binary file asynchronously and evaluates closure.
    async fn filter1000<'a, T: FixedNativeRecord, F>(
        &'a self,
        predicate: F,
        out_buffer: &mut [T; 1000],
    ) -> Result<usize, DbError>
    where
        F: Fn(&T) -> bool + Send + Sync,
    {
        let mut file = self.file.lock().await;
        let record_len = mem::size_of::<T>();

        file.seek(SeekFrom::Start(0)).await.map_err(|_| DbError::Unexpected)?;

        let mut count = 0;
        let mut temp_item = mem::MaybeUninit::<T>::uninit();
        let temp_bytes = unsafe {
            std::slice::from_raw_parts_mut(temp_item.as_mut_ptr() as *mut u8, record_len)
        };

        // Fills up to 1000 matches into out_buffer or stops at EOF
        while count < 1000 {
            match file.read_exact(temp_bytes).await {
                Ok(_) => {
                    let record_ref = unsafe { &*temp_item.as_ptr() };
                    if predicate(record_ref) {
                        out_buffer[count] = *record_ref;
                        count += 1;
                    }
                }
                Err(_) => break, // Reached End-Of-File before filling 1000 matches
            }
        }

        Ok(count)
    }
}