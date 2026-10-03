use std::convert::Infallible;
use std::fs::OpenOptions;
use std::mem;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use memmap2::MmapMut;
use tokio::sync::Mutex;
pub struct FileDbService {
    mmap_mut: Mutex<MmapMut>,
    len: AtomicU64,
    current_id: Mutex<u64>,
}
impl FileDbService {
    pub async fn new(
        base_dir: &str,
        file_name: &str,
        capacity_bytes: u64,
    ) -> Result<Self, std::io::Error> {
        let path = PathBuf::from(base_dir).join(file_name);
        if let Some(parent) = path.parent() {
            if !parent.exists() && !parent.as_os_str().is_empty() {
                tokio::fs::create_dir_all(parent).await?;
            }
        }
        let file = OpenOptions::new().read(true).write(true).create(true).open(path)?;
        if file.metadata()?.len() < capacity_bytes {
            file.set_len(capacity_bytes)?;
        }
        let mmap_mut = unsafe { MmapMut::map_mut(&file) }?;
        let len = mmap_mut
            .as_chunks::<64>()
            .0
            .partition_point(|bytes| bytes != &[0u8; 64]) as u64 * 64;
        let current_id = len / 64;
        Ok(Self {
            mmap_mut: Mutex::new(mmap_mut),
            len: AtomicU64::new(len),
            current_id: Mutex::new(current_id),
        })
    }
}
impl crate::db_service::DbService for FileDbService {
    /// O(1) Stride Write: Copies the raw byte slice directly from stack memory
    /// into the mapped memory, after the last record.
    async fn create_with_id(&self, record: &[u8]) -> Result<(), &'static str> {
        let mut mmap_mut = self.mmap_mut.lock().await;
        if record.len() != 64 {
            return Err("Unexpected");
        }
        let offset = self.len.load(Ordering::Relaxed);
        if offset + 64 > mmap_mut.len() as u64 {
            return Err("Unexpected");
        }
        mmap_mut[offset as usize..offset as usize + 64].copy_from_slice(record);
        self.len.store(offset + 64, Ordering::Relaxed);
        Ok(())
    }
    async fn update_with_id(&self, id: u64, record: &[u8]) -> Result<(), &'static str> {
        let mut mmap_mut = self.mmap_mut.lock().await;
        if record.len() != 64 {
            return Err("Unexpected");
        }
        let offset = id * 64;
        if offset + 64 > self.len.load(Ordering::Relaxed) {
            return Err("NotFound");
        }
        mmap_mut[offset as usize..offset as usize + 64].copy_from_slice(record);
        Ok(())
    }
    /// Fetch by ID: Reads the record where it sits in the mapped memory,
    /// at `base_ptr + id * size_of::<T>()`, into a value on the stack.
    async fn id<'a, T: crate::db_service::FixedNativeRecord>(
        &'a self,
        id: u64,
    ) -> Result<Option<T>, &'static str> {
        let mmap_mut = self.mmap_mut.lock().await;
        let stride = mem::size_of::<T>() as u64;
        let offset = id * stride;
        if offset + stride > self.len.load(Ordering::Relaxed) {
            return Ok(None);
        }
        Ok(
            Some(unsafe {
                std::ptr::read_unaligned(
                    mmap_mut.as_ptr().add(offset as usize) as *const T,
                )
            }),
        )
    }
    /// Cache-Line Scan: Walks the mapped memory and keeps up to 1000 rows of this kind.
    async fn limit1000<'a, T: crate::db_service::FixedNativeRecord>(
        &'a self,
        kind: u8,
        out_buffer: &mut [std::mem::MaybeUninit<T>; 1000],
    ) -> Result<usize, &'static str> {
        let mmap_mut = self.mmap_mut.lock().await;
        let mut count = 0;
        for bytes in mmap_mut[..self.len.load(Ordering::Relaxed) as usize]
            .chunks_exact(mem::size_of::<T>())
        {
            if bytes[crate::db_service::KIND_OFFSET] != kind {
                continue;
            }
            out_buffer[count]
                .write(unsafe { std::ptr::read_unaligned(bytes.as_ptr() as *const T) });
            count += 1;
            if count == 1000 {
                break;
            }
        }
        Ok(count)
    }
    /// Cache-Line Filter: Walks the mapped memory and evaluates closure on each record in place.
    async fn filter1000<
        'a,
        T: crate::db_service::FixedNativeRecord,
        F: Fn(&T) -> bool + Send + Sync,
    >(
        &'a self,
        kind: u8,
        predicate: F,
        out_buffer: &mut [std::mem::MaybeUninit<T>; 1000],
    ) -> Result<usize, &'static str> {
        let mmap_mut = self.mmap_mut.lock().await;
        let mut count = 0;
        for bytes in mmap_mut[..self.len.load(Ordering::Relaxed) as usize]
            .chunks_exact(mem::size_of::<T>())
        {
            if bytes[crate::db_service::KIND_OFFSET] != kind {
                continue;
            }
            let record = unsafe { &*(bytes.as_ptr() as *const T) };
            if predicate(record) {
                out_buffer[count].write(*record);
                count += 1;
                if count == 1000 {
                    break;
                }
            }
        }
        Ok(count)
    }
}
impl crate::id_service::IdService for FileDbService {
    type Error = Infallible;
    async fn next_id(&self) -> crate::id_service::NextId<'_> {
        crate::id_service::NextId::new(self.current_id.lock().await)
    }
}
