pub const KIND_OFFSET: usize = 8;
pub unsafe trait FixedNativeRecord: Copy + Send + Sync + 'static {}
unsafe impl<T: Copy + Send + Sync + 'static> FixedNativeRecord for T {}
pub trait DbService {
    /// Save a record by reference. Returns assigned numeric ID.
    async fn create_with_id(&self, record: &[u8]) -> Result<(), &'static str>;
    /// Overwrite a record at an exact ID via O(1) memory offset arithmetic.
    async fn update_with_id(&self, id: u64, record: &[u8]) -> Result<(), &'static str>;
    /// Zero-copy fetch pointing straight into memory (`base_ptr + id * size`).
    async fn id<'a, T: FixedNativeRecord>(
        &'a self,
        id: u64,
    ) -> Result<Option<T>, &'static str>;
    /// Read up to 1000 contiguous records into a caller-provided output slice.
    async fn limit1000<'a, T: FixedNativeRecord>(
        &'a self,
        kind: u8,
        out_buffer: &mut [std::mem::MaybeUninit<T>; 1000],
    ) -> Result<usize, &'static str>;
    /// Filter records natively using a closure predicate evaluated directly in L1 cache.
    async fn filter1000<'a, T: FixedNativeRecord, F>(
        &'a self,
        kind: u8,
        predicate: F,
        out_buffer: &mut [std::mem::MaybeUninit<T>; 1000],
    ) -> Result<usize, &'static str>
    where
        F: Fn(&T) -> bool + Send + Sync;
}
