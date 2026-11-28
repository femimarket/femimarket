use zerocopy::{FromBytes, Immutable, IntoBytes, KnownLayout};

/// What can go wrong with a Table. No variant holds a String, so making one never touches the heap.
#[derive(Debug, thiserror::Error)]
pub enum TableError {
    #[error("the file could not be opened: {0}")]
    Open(std::io::Error),
    #[error("the file could not be measured: {0}")]
    Measure(std::io::Error),
    #[error("the file could not be made {0} bytes long: {1}")]
    Size(u64, std::io::Error),
    #[error("the file could not be mapped: {0}")]
    Map(std::io::Error),
    #[error("the file could not be read as records")]
    Records,
    #[error("an all-zero record would end the records, so it is not written")]
    AllZero,
    #[error("the file is full: {0} records")]
    Full(usize),
    #[error("there is no record {0}")]
    Missing(u64),
}

/// Every row type starts with its first 64 bytes, a First64 copied from its record. A row type without one does not
/// compile: Table needs this trait, and Table::open checks First64 is exactly 64 bytes.
pub trait Row {
    /// The type of the row's first 64 bytes.
    type First64;
    /// Zeroes the row's first 64 bytes, then fills them from its record. Table runs it on every row before writing
    /// it, and on every saved row at open.
    fn materialise(&mut self);
    /// The row's first 64 bytes, in place.
    fn first_64(&self) -> &Self::First64;
}

/// Where a row type's rows are stored and what runs once they are mapped. A row type without it cannot be opened.
pub trait Stored: Sized {
    /// The file's name inside dir.
    const FILE: &'static str;
    /// true: open empties the file before mapping it, so after_open starts from a fresh file.
    const FRESH: bool;
    /// What after_open needs: () for nothing, or the tables it reads.
    type Needs<'a>;
    /// Runs once open has mapped the file, on every row the file has room for.
    fn after_open(rows: &mut [Self], needs: Self::Needs<'_>) -> Result<(), TableError>;
}

/// One file of fixed-size records T, made `capacity_bytes` long once and mapped once, as FileDbService is: records
/// are read where they sit, nothing copied. The records run from the start of the file to the first all-zero record;
/// open counts them once, and append keeps the count.
pub struct Table<T> {
    /// The whole file, mapped once, read and written where it sits.
    map: memmap2::MmapMut,
    /// How many records the file holds.
    count: usize,
    /// The record type; holds nothing.
    _record: std::marker::PhantomData<T>,
}

impl<T: Row + Stored + FromBytes + IntoBytes + KnownLayout + Immutable> Table<T> {
    /// Opens or creates dir/T::FILE, makes it `capacity_bytes` long when it is shorter (never shorter), maps it, runs
    /// T::after_open, then fills every row's first 64 bytes, so rows saved by older code get the current ones.
    pub fn open(
        dir: &std::path::Path,
        capacity_bytes: u64,
        needs: T::Needs<'_>,
    ) -> Result<Self, TableError> {
        const {
            assert!(
                size_of::<T::First64>() == 64,
                "a row's First64 is exactly 64 bytes"
            )
        };
        let file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(T::FRESH)
            .open(dir.join(T::FILE))
            .map_err(TableError::Open)?;
        if file.metadata().map_err(TableError::Measure)?.len() < capacity_bytes {
            file.set_len(capacity_bytes)
                .map_err(|error| TableError::Size(capacity_bytes, error))?;
        }
        let mut map = unsafe { memmap2::MmapMut::map_mut(&file) }.map_err(TableError::Map)?;
        let room = map.len() / size_of::<T>();
        let (rows, _) = <[T]>::mut_from_prefix_with_elems(&mut map[..], room)
            .map_err(|_| TableError::Records)?;
        T::after_open(rows, needs)?;
        let count = rows.partition_point(|row| row.as_bytes().iter().any(|byte| *byte != 0));
        for row in &mut rows[..count] {
            row.materialise();
        }
        Ok(Self {
            map,
            count,
            _record: std::marker::PhantomData,
        })
    }

    /// Every record, in place: record n (1-based) is records[n - 1].
    pub fn records(&self) -> Result<&[T], TableError> {
        <[T]>::ref_from_prefix_with_elems(&self.map[..], self.count)
            .map(|(records, _)| records)
            .map_err(|_| TableError::Records)
    }

    /// Row `id` (1-based), in place.
    pub fn id(&self, id: u64) -> Result<Option<&T>, TableError> {
        let rows = self.records()?;
        Ok(id.checked_sub(1).and_then(|index| rows.get(index as usize)))
    }

    /// Row `id` (1-based), in place, to change. The caller runs materialise on it once it has.
    pub fn id_mut(&mut self, id: u64) -> Result<Option<&mut T>, TableError> {
        let count = self.count;
        let (rows, _) = <[T]>::mut_from_prefix_with_elems(&mut self.map[..], count)
            .map_err(|_| TableError::Records)?;
        Ok(id
            .checked_sub(1)
            .and_then(|index| rows.get_mut(index as usize)))
    }

    /// The rows whose first 64 bytes `keep` accepts, in place: a scan reads only those 64 bytes of each row.
    pub fn filter64<'a>(
        &'a self,
        keep: impl Fn(&T::First64) -> bool + 'a,
    ) -> Result<impl Iterator<Item = &'a T>, TableError> {
        Ok(self
            .records()?
            .iter()
            .filter(move |row| keep(row.first_64())))
    }

    /// The rows whose first 64 bytes `order` calls Equal, in place: two binary searches that read only those 64 bytes
    /// of each row they visit. The rows must be sorted so `order` gives Less, then Equal, then Greater.
    pub fn binary_filter64(
        &self,
        order: impl Fn(&T::First64) -> std::cmp::Ordering,
    ) -> Result<std::slice::Iter<'_, T>, TableError> {
        let rows = self.records()?;
        let start = rows.partition_point(|row| order(row.first_64()).is_lt());
        let end = start + rows[start..].partition_point(|row| order(row.first_64()).is_eq());
        Ok(rows[start..end].iter())
    }

    /// Writes the record after the last one, in the map, and answers its id (1-based). An all-zero record would end
    /// the records, so it is refused; so is a record past the file's capacity.
    pub fn append(&mut self, record: &mut T) -> Result<u64, TableError> {
        record.materialise();
        if record.as_bytes().iter().all(|byte| *byte == 0) {
            return Err(TableError::AllZero);
        }
        let offset = self.count * size_of::<T>();
        self.map
            .get_mut(offset..offset + size_of::<T>())
            .ok_or(TableError::Full(self.count))?
            .copy_from_slice(record.as_bytes());
        self.count += 1;
        Ok(self.count as u64)
    }

    /// Writes the record over record `id` (1-based), in the map. A record past the last one is refused, and so is an
    /// all-zero record: it would end the records.
    pub fn set(&mut self, id: u64, record: &mut T) -> Result<(), TableError> {
        record.materialise();
        if record.as_bytes().iter().all(|byte| *byte == 0) {
            return Err(TableError::AllZero);
        }
        let index = id
            .checked_sub(1)
            .filter(|index| (*index as usize) < self.count)
            .ok_or(TableError::Missing(id))? as usize;
        let offset = index * size_of::<T>();
        self.map[offset..offset + size_of::<T>()].copy_from_slice(record.as_bytes());
        Ok(())
    }

    /// Rewrites the table file from `old_row_size` to the compiled `size_of::<T>()`.
    /// Preserves existing fields (0..old_row_size) and zero-fills newly appended bytes.
    pub fn migrate(dir: &std::path::Path, old_row_size: usize) -> Result<(), TableError> {
        let file_path = dir.join(T::FILE);
        let new_row_size = std::mem::size_of::<T>();

        let old_file = std::fs::File::open(&file_path).map_err(TableError::Open)?;
        let old_map = unsafe { memmap2::Mmap::map(&old_file) }.map_err(TableError::Map)?;
        let count = old_map.len() / old_row_size;

        let temp_path = dir.join(format!("{}.migrating", T::FILE));
        let temp_file = std::fs::OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(true)
            .open(&temp_path)
            .map_err(TableError::Open)?;

        let target_len = (count * new_row_size) as u64;
        temp_file
            .set_len(target_len)
            .map_err(|e| TableError::Size(target_len, e))?;

        {
            let mut new_map =
                unsafe { memmap2::MmapMut::map_mut(&temp_file) }.map_err(TableError::Map)?;

            for i in 0..count {
                let old_start = i * old_row_size;
                let old_slice = &old_map[old_start..old_start + old_row_size];

                // Stop at empty tail capacity
                if old_slice.iter().all(|&b| b == 0) {
                    break;
                }

                let new_start = i * new_row_size;
                // 1. Copy old data verbatim
                new_map[new_start..new_start + old_row_size].copy_from_slice(old_slice);
                // 2. Zero-initialize newly added trailing bytes
                new_map[new_start + old_row_size..new_start + new_row_size].fill(0);
            }
            new_map.flush().map_err(TableError::Open)?;
        }

        std::fs::rename(temp_path, file_path).map_err(TableError::Open)?;
        Ok(())
    }
}
