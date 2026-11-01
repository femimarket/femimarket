use zerocopy::FromZeros;

use super::song::Song;
use crate::core::table::{Row, Stored, Table, TableError};

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Like64 {
    /// The song it is for: row n is song n.
    pub song: u64, // Offset 0..8  (8 bytes)
    /// How much the song is liked, from 0 (not at all) to 255.
    pub rating: u8, // Offset 8..9  (1 byte)
    /// Unused.
    pub _pad: [u8; 55], // Offset 9..64 (55 bytes)
}

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Like {
    /// The first 64 bytes: copied from the fields of the same names.
    _64: Like64, // Offset 0..64   (64 bytes)
    /// The song it is for: row n is song n.
    pub song: u64, // Offset 64..72  (8 bytes)
    /// How much the song is liked, from 0 (not at all) to 255.
    pub rating: u8, // Offset 72..73  (1 byte)
    /// Unused.
    pub _pad: [u8; 55], // Offset 73..128 (55 bytes)
}

impl Row for Like {
    type First64 = Like64;

    /// Zeroes the first 64 bytes, then copies the song and the rating into them, verbatim.
    fn materialise(&mut self) {
        self._64 = Like64::new_zeroed();
        self._64.song = self.song;
        self._64.rating = self.rating;
    }

    fn first_64(&self) -> &Self::First64 {
        &self._64
    }
}

const _: () = assert!(std::mem::size_of::<Like>() == 128);
const _: () = assert!(std::mem::offset_of!(Like, _64) == 0);

impl Stored for Like {
    const FILE: &'static str = "like";
    const FRESH: bool = false;
    type Needs<'a> = &'a Table<Song>;

    /// Gives every song without a row one, rated 0, so row n exists for song n and Table::set can write it.
    fn after_open(rows: &mut [Self], songs: &Table<Song>) -> Result<(), TableError> {
        for index in 0..songs.records()?.len() {
            let row = rows.get_mut(index).ok_or(TableError::Full(index))?;
            if row.song == 0 {
                row.song = index as u64 + 1;
            }
        }
        Ok(())
    }
}
