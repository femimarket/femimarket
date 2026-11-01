use zerocopy::FromZeros;

use crate::core::table::{Row, Stored, TableError};

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Distance64 {
    /// The two coords, made by Distance::key: the same key from A to B as from B to A.
    pub key: u128, // Offset 0..16  (16 bytes)
    /// The distance between them in metres.
    pub metres: u32, // Offset 16..20 (4 bytes)
    /// Unused.
    pub _pad: [u8; 44], // Offset 20..64 (44 bytes)
}

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Distance {
    /// The first 64 bytes: copied from the fields of the same names.
    _64: Distance64, // Offset 0..64   (64 bytes)
    /// The two coords, made by Distance::key: the same key from A to B as from B to A.
    pub key: u128, // Offset 64..80  (16 bytes)
    /// The distance between them in metres.
    pub metres: u32, // Offset 80..84  (4 bytes)
    /// Unused.
    pub _pad: [u8; 44], // Offset 84..128 (44 bytes)
}

impl Distance {
    /// The key for two coords, each (lat, lon) in degrees times 10,000,000: the lower coord first, so the order they
    /// are given in never changes it.
    pub fn key(a: (i32, i32), b: (i32, i32)) -> u128 {
        let (first, second) = if a <= b { (a, b) } else { (b, a) };
        u128::from(first.0 as u32) << 96
            | u128::from(first.1 as u32) << 64
            | u128::from(second.0 as u32) << 32
            | u128::from(second.1 as u32)
    }
}

impl Row for Distance {
    type First64 = Distance64;

    /// Zeroes the first 64 bytes, then copies the key and the metres into them, verbatim.
    fn materialise(&mut self) {
        self._64 = Distance64::new_zeroed();
        self._64.key = self.key;
        self._64.metres = self.metres;
    }

    fn first_64(&self) -> &Self::First64 {
        &self._64
    }
}

const _: () = assert!(std::mem::size_of::<Distance>() == 128);
const _: () = assert!(std::mem::offset_of!(Distance, _64) == 0);

impl Stored for Distance {
    const FILE: &'static str = "distance";
    const FRESH: bool = false;
    type Needs<'a> = ();

    fn after_open(_rows: &mut [Self], _needs: ()) -> Result<(), TableError> {
        Ok(())
    }
}
