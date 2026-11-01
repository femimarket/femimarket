use zerocopy::FromZeros;

use crate::core::table::{Row, Stored, TableError};

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Coord64 {
    /// Its latitude in degrees times 10,000,000: seven decimal places.
    pub lat: i32, // Offset 0..4  (4 bytes)
    /// Its longitude in degrees times 10,000,000: seven decimal places.
    pub lon: i32, // Offset 4..8  (4 bytes)
    /// Unused.
    pub _pad: [u8; 56], // Offset 8..64 (56 bytes)
}

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Coord {
    /// The first 64 bytes: copied from the fields of the same names.
    _64: Coord64, // Offset 0..64    (64 bytes)
    /// Its latitude in degrees times 10,000,000: seven decimal places.
    pub lat: i32, // Offset 64..68   (4 bytes)
    /// Its longitude in degrees times 10,000,000: seven decimal places.
    pub lon: i32, // Offset 68..72   (4 bytes)
    /// The server clock when it was added or last changed, ms since 1970.
    pub time: i64, // Offset 72..80   (8 bytes)
    /// Who added or last changed it.
    pub who: [u8; 32], // Offset 80..112  (32 bytes)
    /// Its name, held by no other coord; zeroes = none.
    pub name: [u8; 64], // Offset 112..176 (64 bytes)
    /// Its postcode; zeroes = none.
    pub postcode: [u8; 16], // Offset 176..192 (16 bytes)
}

impl Row for Coord {
    type First64 = Coord64;

    /// Zeroes the first 64 bytes, then copies the latitude and the longitude into them, verbatim.
    fn materialise(&mut self) {
        self._64 = Coord64::new_zeroed();
        self._64.lat = self.lat;
        self._64.lon = self.lon;
    }

    fn first_64(&self) -> &Self::First64 {
        &self._64
    }
}

const _: () = assert!(std::mem::size_of::<Coord>() == 192);
const _: () = assert!(std::mem::offset_of!(Coord, _64) == 0);

impl Stored for Coord {
    const FILE: &'static str = "coord";
    const FRESH: bool = false;
    type Needs<'a> = ();

    fn after_open(_rows: &mut [Self], _needs: ()) -> Result<(), TableError> {
        Ok(())
    }
}
