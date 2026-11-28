use zerocopy::FromZeros;

use crate::core::table::{Row, Stored, TableError};

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Outcome64 {
    /// The person it is for: the person's id.
    pub person: u64, // Offset 0..8   (8 bytes)
    /// The day to look at it again, days since 1970.
    pub review: i32, // Offset 8..12  (4 bytes)
    /// What they want: one of the GOAL_ consts.
    pub goal: u16, // Offset 12..14 (2 bytes)
    /// How far it has come: one of the PROGRESS_ consts.
    pub progress: u8, // Offset 14..15 (1 byte)
    /// Unused.
    pub _pad: [u8; 1], // Offset 15..16 (1 byte)
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 16..24 (8 bytes)
    /// Unused.
    pub _pad_after_id: [u8; 40], // Offset 24..64 (40 bytes)
}

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Outcome {
    /// The first 64 bytes: copied from the fields of the same names.
    _64: Outcome64, // Offset 0..64   (64 bytes)
    /// The person it is for: the person's id.
    pub person: u64, // Offset 64..72  (8 bytes)
    /// The server clock when it was added or last changed, ms since 1970.
    pub time: i64, // Offset 72..80  (8 bytes)
    /// The day to look at it again, days since 1970.
    pub review: i32, // Offset 80..84  (4 bytes)
    /// What they want: one of the GOAL_ consts.
    pub goal: u16, // Offset 84..86  (2 bytes)
    /// How far it has come: one of the PROGRESS_ consts.
    pub progress: u8, // Offset 86..87  (1 byte)
    /// How staff help most, one of the HELP_ consts.
    pub help: u8, // Offset 87..88  (1 byte)
    /// This row's own id: given once when the row is first written, never changed, and what other rows link to.
    pub id: u64, // Offset 88..96 (8 bytes)
    /// Who added or last changed it.
    pub who: [u8; 32], // Offset 96..128 (32 bytes)
}

impl Outcome {
    pub const GOAL_STAY_AT_HOME: u16 = 1;
    pub const GOAL_STAY_INDEPENDENT: u16 = 2;
    pub const GOAL_REGAIN_ABILITY: u16 = 3;
    pub const GOAL_STAY_SAFE: u16 = 4;
    pub const GOAL_NO_FALLS: u16 = 5;
    pub const GOAL_KEEP_CLEAN: u16 = 6;
    pub const GOAL_EAT_WELL: u16 = 7;
    pub const GOAL_DRINK_ENOUGH: u16 = 8;
    pub const GOAL_HEALTHY_SKIN: u16 = 9;
    pub const GOAL_PAIN_CONTROLLED: u16 = 10;
    pub const GOAL_MEDICINE_ON_TIME: u16 = 11;
    pub const GOAL_STAY_CONTINENT: u16 = 12;
    pub const GOAL_SEE_PEOPLE: u16 = 13;
    pub const GOAL_GO_OUT: u16 = 14;
    pub const GOAL_KEEP_FAITH: u16 = 15;
    pub const GOAL_FEEL_CALM: u16 = 16;
    pub const GOAL_KEEP_HOME_TIDY: u16 = 17;
    pub const GOAL_SPEECH_BETTER: u16 = 18;
    pub const GOAL_SUPPORT_FAMILY_CARER: u16 = 19;
    pub const GOAL_COMFORTABLE_AT_END: u16 = 20;
    pub const GOAL_DIE_AT_HOME: u16 = 21;

    pub const PROGRESS_NOT_STARTED: u8 = 0;
    pub const PROGRESS_SOME: u8 = 1;
    pub const PROGRESS_MET: u8 = 2;
    pub const PROGRESS_GOING_BACK: u8 = 3;
    pub const PROGRESS_NO_LONGER_WANTED: u8 = 4;

    pub const HELP_DO_WITH_THEM: u8 = 1;
    pub const HELP_DO_FOR_THEM: u8 = 2;
    pub const HELP_ENCOURAGE: u8 = 3;
    pub const HELP_WATCH_AND_REPORT: u8 = 4;
    pub const HELP_KEEP_ROUTINE: u8 = 5;
}

impl Row for Outcome {
    type First64 = Outcome64;

    /// Zeroes the first 64 bytes, then copies into them the record's fields of the same names, verbatim.
    fn materialise(&mut self) {
        self._64 = Outcome64::new_zeroed();
        self._64.id = self.id;
        self._64.person = self.person;
        self._64.review = self.review;
        self._64.goal = self.goal;
        self._64.progress = self.progress;
    }

    fn first_64(&self) -> &Self::First64 {
        &self._64
    }
}

const _: () = assert!(std::mem::size_of::<Outcome>() == 128);
const _: () = assert!(std::mem::offset_of!(Outcome, _64) == 0);

impl Stored for Outcome {
    const FILE: &'static str = "outcome";
    const FRESH: bool = false;
    type Needs<'a> = ();

    fn after_open(_rows: &mut [Self], _needs: ()) -> Result<(), TableError> {
        Ok(())
    }
}
