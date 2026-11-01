use zerocopy::FromZeros;

use super::song::Song;
use crate::core::table::{Row, Stored, Table, TableError};

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Search64 {
    /// The song the key is found in.
    pub song: u64, // Offset 0..8  (8 bytes)
    /// Where the text was found: one of the FIELD_ consts.
    pub field: u8, // Offset 8..9  (1 byte)
    /// The search prefix: the first 1 to 55 bytes of line, zero padded.
    pub text: [u8; 55], // Offset 9..64 (55 bytes)
}

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Search {
    /// The first 64 bytes: copied from the fields of the same names.
    _64: Search64, // Offset 0..64    (64 bytes)
    /// The song the key is found in.
    pub song: u64, // Offset 64..72   (8 bytes)
    /// The search prefix: the first 1 to 55 bytes of line, zero padded.
    pub text: [u8; 55], // Offset 72..127  (55 bytes)
    /// Where the text was found: one of the FIELD_ consts.
    pub field: u8, // Offset 127..128 (1 byte)
    /// Whole words as they read, from a word's start to its line's end, zero padded, cut at 128 bytes.
    pub line: [u8; 128], // Offset 128..256 (128 bytes)
}

impl Search {
    pub const FIELD_LYRICS: u8 = 1;
    pub const FIELD_NAME: u8 = 2;
    pub const FIELD_PROJECT: u8 = 3;
    pub const FIELD_GENRE: u8 = 4;
}

impl Row for Search {
    type First64 = Search64;

    /// Zeroes the first 64 bytes, then copies the song, the field and the text into them, verbatim.
    fn materialise(&mut self) {
        self._64 = Search64::new_zeroed();
        self._64.song = self.song;
        self._64.field = self.field;
        self._64.text = self.text;
    }

    fn first_64(&self) -> &Self::First64 {
        &self._64
    }
}

const _: () = assert!(std::mem::size_of::<Search>() == 256);
const _: () = assert!(std::mem::offset_of!(Search, _64) == 0);

impl Stored for Search {
    const FILE: &'static str = "search";
    const FRESH: bool = true;
    type Needs<'a> = (&'a Table<Song>, u8);

    /// Writes one row per char prefix of every key starting with `first` into the fresh file: a key runs from a word's
    /// start to its line's end in a song's lyrics, name, project or genre, and a prefix is its first 1 to 55 bytes. Then
    /// each song is kept once per prefix, under its best field, and the rows are ranked by prefix, lyrics first, then
    /// newest song.
    fn after_open(rows: &mut [Self], (songs, first): (&Table<Song>, u8)) -> Result<(), TableError> {
        let mut count = 0;
        for (index, song) in songs.records()?.iter().enumerate() {
            for (field, text) in [
                (Self::FIELD_LYRICS, &song.lyrics[..]),
                (Self::FIELD_NAME, &song.name[..]),
                (Self::FIELD_PROJECT, &song.project[..]),
                (Self::FIELD_GENRE, &song.genre[..]),
            ] {
                let text = &text[..text
                    .iter()
                    .position(|byte| *byte == 0)
                    .unwrap_or(text.len())];
                // A word starts at a byte that is not a space or a line break, after a space, a line break or the
                // start; its key runs to the end of its line, at most 128 bytes.
                for start in 0..text.len() {
                    let before = text.get(start.wrapping_sub(1)).copied().unwrap_or(b'\n');
                    if text[start] != first || !b" \n".contains(&before) {
                        continue;
                    }
                    let line_length = text[start..]
                        .iter()
                        .position(|byte| *byte == b'\n')
                        .unwrap_or(text.len() - start);
                    let key = &text[start..start + line_length.min(128)];
                    // Every prefix, up to 55 bytes, where typed text is cut.
                    for length in 1..=key.len().min(55) {
                        let row = rows.get_mut(count).ok_or(TableError::Full(count))?;
                        row.song = index as u64 + 1;
                        row.field = field;
                        row.text[..length].copy_from_slice(&key[..length]);
                        row.line[..key.len()].copy_from_slice(key);
                        count += 1;
                    }
                }
            }
        }
        rows[..count].sort_unstable_by(|a, b| {
            a.text
                .cmp(&b.text)
                .then(a.song.cmp(&b.song))
                .then(a.field.cmp(&b.field))
        });
        let mut kept = 0;
        for index in 0..count {
            if kept > 0
                && rows[kept - 1].text == rows[index].text
                && rows[kept - 1].song == rows[index].song
            {
                continue;
            }
            rows.swap(kept, index);
            kept += 1;
        }
        rows[kept..count].fill_with(Self::new_zeroed);
        rows[..kept].sort_unstable_by(|a, b| {
            a.text
                .cmp(&b.text)
                .then(a.field.cmp(&b.field))
                .then(b.song.cmp(&a.song))
        });
        Ok(())
    }
}
