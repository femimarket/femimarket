use std::convert::Infallible;
use std::mem;
use std::path::PathBuf;
use tokio::fs::{File, OpenOptions};
use tokio::io::{AsyncReadExt, AsyncSeekExt, AsyncWriteExt, SeekFrom};
use tokio::sync::Mutex;
use crate::db_service::{DbError, DbService, FixedNativeRecord, KIND_OFFSET};
use crate::id_service::{IdService, NextId};

// 3. FileDbService Struct (Holds Async File Handle)
pub struct FileDbService {
    file: Mutex<File>,
    current_id: Mutex<u64>,
    size: u64,
}

impl FileDbService {
    pub async fn new(file_path: &str, size: u64) -> Result<Self, std::io::Error> {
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

        let file_len = file.seek(SeekFrom::End(0)).await?;
        let current_id = if size == 0 { 0 } else { file_len / size };

        Ok(Self {
            file: Mutex::new(file),
            current_id: Mutex::new(current_id),
            size,
        })
    }
}

// 4. Trait Implementation
impl DbService for FileDbService {
    /// Async O(1) Stride Write: Seeks asynchronously to `id * size_of::<T>()`
    /// and writes the raw byte slice directly from stack memory.
    async fn create_with_id(&self, record: &[u8]) -> Result<(), DbError> {
        let mut file = self.file.lock().await;

        if self.size == 0 || record.len() as u64 != self.size {
            return Err(DbError::Unexpected);
        }

        // Seek to end of file to determine next available slot index
        let file_len = file.seek(SeekFrom::End(0)).await.map_err(|_| DbError::Unexpected)?;
        let assigned_id = file_len / self.size;

        file.write_all(record).await.map_err(|_| DbError::Unexpected)?;
        file.flush().await.map_err(|_| DbError::Unexpected)?;

        Ok(())
    }

    async fn update_with_id(&self, id:u64, record: &[u8]) -> Result<(), DbError> {
        let mut file = self.file.lock().await;

        if record.len() as u64 != self.size {
            return Err(DbError::Unexpected);
        }

        let offset = id * self.size;

        // Safety guard: Ensure slot `id` exists before overwriting
        let file_len = file.seek(SeekFrom::End(0)).await.map_err(|_| DbError::Unexpected)?;
        if offset + self.size > file_len {
            return Err(DbError::NotFound);
        }

        file.seek(SeekFrom::Start(offset)).await.map_err(|_| DbError::Unexpected)?;

        file.write_all(record).await.map_err(|_| DbError::Unexpected)?;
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

    /// Async Cache-Line Scan: Sweeps the file and keeps up to 1000 rows of this kind.
    async fn limit1000<'a, T: FixedNativeRecord>(
        &'a self,
        kind: u8,
        out_buffer: &mut [std::mem::MaybeUninit<T>; 1000],
    ) -> Result<usize, DbError> {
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
                if bytes[KIND_OFFSET] != kind {
                    continue;
                }
                out_buffer[count].write(unsafe { std::ptr::read_unaligned(bytes.as_ptr() as *const T) });
                count += 1;
                if count == 1000 {
                    break;
                }
            }
        }

        Ok(count)
    }

    /// Async Cache-Line Filter: Sweeps binary file asynchronously and evaluates closure.
    async fn filter1000<'a, T: FixedNativeRecord, F>(
        &'a self,
        kind: u8,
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
                if bytes[KIND_OFFSET] != kind {
                    continue;
                }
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