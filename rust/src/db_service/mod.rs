
pub const KIND_OFFSET: usize = 8;

pub unsafe trait FixedNativeRecord: Copy + Send + Sync + 'static {}

unsafe impl<T: Copy + Send + Sync + 'static> FixedNativeRecord for T {}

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
    async fn create_with_id(&self, record: &[u8]) -> Result<(), DbError>;

    /// Overwrite a record at an exact ID via O(1) memory offset arithmetic.
    async fn update_with_id(&self, id: u64, record: &[u8]) -> Result<(), DbError>;

    /// Zero-copy fetch pointing straight into memory (`base_ptr + id * size`).
    async fn id<'a, T: FixedNativeRecord>(&'a self, id: u64) -> Result<Option<T>, DbError>;

    /// Read up to 1000 contiguous records into a caller-provided output slice.
    async fn limit1000<'a, T: FixedNativeRecord>(
        &'a self,
        kind: u8,
        out_buffer: &mut [std::mem::MaybeUninit<T>; 1000],
    ) -> Result<usize, DbError>;

    /// Filter records natively using a closure predicate evaluated directly in L1 cache.
    async fn filter1000<'a, T: FixedNativeRecord, F>(
        &'a self,
        kind: u8,
        predicate: F,
        out_buffer: &mut [std::mem::MaybeUninit<T>; 1000],
    ) -> Result<usize, DbError>
    where
        F: Fn(&T) -> bool + Send + Sync;
}



