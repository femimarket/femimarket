use zerocopy::FromZeros;

use crate::core::table::{Row, Stored, TableError};

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Writing64 {
    /// This row's own id: its place in the table, from 1, given when it is written and never changed.
    pub id: u64, // Offset 0..8   (8 bytes)
    /// Whether it was taken out: one of the REMOVED_ consts.
    pub removed: u8, // Offset 8..9   (1 byte)
    /// The senses any of its lines draws on: SENSE_ consts added together.
    pub senses: u8, // Offset 9..10  (1 byte)
    /// The jobs its sections do: bit job - 1 set for each JOB_ const chosen.
    pub jobs: u8, // Offset 10..11 (1 byte)
    /// The stabilities its sections have: bit stability - 1 set for each STABILITY_ const chosen.
    pub stability: u8, // Offset 11..12 (1 byte)
    /// The language most of its words are in, the first of them on a tie: row n of the language table.
    pub language: u32, // Offset 12..16 (4 bytes)
    /// What its lines chose for new_bit, task_direction, task_effect, obstacle, subtext and who, in that order: bit value - 1 set for each const chosen.
    pub line_fields: [u16; 6], // Offset 16..28 (12 bytes)
    /// The title, zero padded, cut where a letter ends when it does not fit.
    pub title: [u8; 36], // Offset 28..64 (36 bytes)
}

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Writing {
    /// The first 64 bytes: copied from the fields of the same names.
    _64: Writing64, // Offset 0..64        (64 bytes)
    /// This row's own id: its place in the table, from 1, given when it is written and never changed.
    pub id: u64, // Offset 64..72       (8 bytes)
    /// Unused. It marked that the writing had a sound, which is read from the upload rows now.
    pub _pad_4: [u8; 8], // Offset 72..80       (8 bytes)
    /// Who speaks to whom: one of the POINT_OF_VIEW_ consts, 0 when not chosen.
    pub point_of_view: u8, // Offset 80..81       (1 byte)
    /// Who it is about or spoken to: one of the WHO_ consts, 0 when not chosen.
    pub who: u8, // Offset 81..82       (1 byte)
    /// When it happens: one of the WHEN_ consts, 0 when not chosen.
    pub when: u8, // Offset 82..83       (1 byte)
    /// Where it happens: one of the PLACE_ consts, 0 when not chosen.
    pub place: u8, // Offset 83..84       (1 byte)
    /// The super-objective's direction, what the speaker wants across the whole piece: one of the WANT_DIRECTION_ consts, 0 when not chosen.
    pub want_direction: u8, // Offset 84..85       (1 byte)
    /// The super-objective's effect on the other: one of the WANT_EFFECT_ consts, 0 when not chosen.
    pub want_effect: u8, // Offset 85..86       (1 byte)
    /// How far it reaches, who it is made for: one of the AUDIENCE_ consts, 0 when not chosen.
    pub audience: u8, // Offset 86..87       (1 byte)
    /// What the audience already has with the subject: one of the INSIGHT_ consts, 0 when not chosen.
    pub insight: u8, // Offset 87..88       (1 byte)
    /// What the audience should do afterwards: one of the RESPONSE_ consts, 0 when not chosen.
    pub response: u8, // Offset 88..89       (1 byte)
    /// How it should sound: one of the TONE_ consts, 0 when not chosen.
    pub tone: u8, // Offset 89..90       (1 byte)
    /// Whether it was taken out: one of the REMOVED_ consts.
    pub removed: u8, // Offset 90..91       (1 byte)
    /// The senses any of its lines draws on: SENSE_ consts added together.
    pub senses: u8, // Offset 91..92       (1 byte)
    /// The jobs its sections do: bit job - 1 set for each JOB_ const chosen.
    pub jobs: u8, // Offset 92..93       (1 byte)
    /// The stabilities its sections have: bit stability - 1 set for each STABILITY_ const chosen.
    pub stability: u8, // Offset 93..94       (1 byte)
    /// Unused.
    pub _pad: [u8; 6], // Offset 94..100      (6 bytes)
    /// The language most of its words are in, the first of them on a tie: row n of the language table.
    pub language: u32, // Offset 100..104     (4 bytes)
    /// How many of its section slots are in use, from the first.
    pub sections: u16, // Offset 104..106     (2 bytes)
    /// How many of its line slots are in use, from the first.
    pub lines: u16, // Offset 106..108     (2 bytes)
    /// How many of its part slots are in use, from the first.
    pub parts: u16, // Offset 108..110     (2 bytes)
    /// How many of its phrase slots are in use, from the first.
    pub phrases: u16, // Offset 110..112     (2 bytes)
    /// What its lines chose for new_bit, task_direction, task_effect, obstacle, subtext and who, in that order: bit value - 1 set for each const chosen.
    pub line_fields: [u16; 6], // Offset 112..124     (12 bytes)
    /// Unused.
    pub _pad_2: [u8; 4], // Offset 124..128     (4 bytes)
    /// The title, zero padded, cut where a letter ends when it does not fit.
    pub title: [u8; 36], // Offset 128..164     (36 bytes)
    /// Unused.
    pub _pad_3: [u8; 4], // Offset 164..168     (4 bytes)
    /// How many times it has been written since it was made: one more after every change, so a change made from
    /// an older read of it can be told apart and refused.
    pub version: u64, // Offset 168..176     (8 bytes)
    /// When it was last written, in seconds since 1970: stamped with every change, so a device that holds a copy can
    /// ask for only the writings changed since the newest it holds.
    pub changed: u64, // Offset 176..184     (8 bytes)
    /// When it was made, in milliseconds since 1970 by the clock of the device it was made on.
    pub created: u64, // Offset 184..192     (8 bytes)
    /// The single message, zero padded, cut where a letter ends when it does not fit.
    pub message: [u8; 64], // Offset 192..256     (64 bytes)
    /// Its sections in reading order, the first `sections` of them in use.
    pub section_slots: [Section; 16], // Offset 256..384     (128 bytes)
    /// Its lines in reading order, the first `lines` of them in use.
    pub line_slots: [Line; 256], // Offset 384..65920   (65536 bytes)
    /// Its words in reading order, the first `parts` of them in use.
    pub part_slots: [Part; 2048], // Offset 65920..229760 (163840 bytes)
    /// Its phrases, the first `phrases` of them in use.
    pub phrase_slots: [Phrase; 128], // Offset 229760..231808 (2048 bytes)
    /// What the author wrote about each line: slot k is line k's, the first `lines` of them in use.
    pub note_slots: [Note; 256], // Offset 231808..297344 (65536 bytes)
}

    impl Writing {
        pub const POINT_OF_VIEW_FIRST: u8 = 1;
        pub const POINT_OF_VIEW_SECOND: u8 = 2;
        pub const POINT_OF_VIEW_THIRD: u8 = 3;
        pub const POINT_OF_VIEW_DIRECT_ADDRESS: u8 = 4;
        pub const POINT_OF_VIEW_MIXED: u8 = 5;

    pub const WHO_SELF: u8 = 1;
    pub const WHO_LOVER: u8 = 2;
    pub const WHO_FAMILY: u8 = 3;
    pub const WHO_FRIEND: u8 = 4;
    pub const WHO_ENEMY: u8 = 5;
    pub const WHO_STRANGER: u8 = 6;
    pub const WHO_GROUP: u8 = 7;
    pub const WHO_HIGHER_POWER: u8 = 8;
    pub const WHO_THING: u8 = 9;

    pub const WHEN_PAST: u8 = 1;
    pub const WHEN_PRESENT: u8 = 2;
    pub const WHEN_FUTURE: u8 = 3;
    pub const WHEN_TIMELESS: u8 = 4;

    pub const PLACE_HOME: u8 = 1;
    pub const PLACE_PUBLIC: u8 = 2;
    pub const PLACE_NATURE: u8 = 3;
    pub const PLACE_MOVING: u8 = 4;
    pub const PLACE_IMAGINED: u8 = 5;
    pub const PLACE_NONE: u8 = 6;

    pub const WANT_DIRECTION_CLOSER: u8 = 1;
    pub const WANT_DIRECTION_APART: u8 = 2;
    pub const WANT_DIRECTION_KEEP: u8 = 3;

    pub const WANT_EFFECT_NURTURE: u8 = 1;
    pub const WANT_EFFECT_USE: u8 = 2;
    pub const WANT_EFFECT_DAMAGE: u8 = 3;

    pub const AUDIENCE_SELF: u8 = 1;
    pub const AUDIENCE_ONE_PERSON: u8 = 2;
    pub const AUDIENCE_CIRCLE: u8 = 3;
    pub const AUDIENCE_PUBLIC: u8 = 4;

    pub const INSIGHT_LIVED_IT: u8 = 1;
    pub const INSIGHT_FEARS_IT: u8 = 2;
    pub const INSIGHT_WANTS_IT: u8 = 3;
    pub const INSIGHT_DENIES_IT: u8 = 4;
    pub const INSIGHT_NEVER_KNEW_IT: u8 = 5;

    pub const RESPONSE_THINK: u8 = 1;
    pub const RESPONSE_FEEL: u8 = 2;
    pub const RESPONSE_DO: u8 = 3;

    pub const TONE_JOY: u8 = 1;
    pub const TONE_TRUST: u8 = 2;
    pub const TONE_FEAR: u8 = 3;
    pub const TONE_SURPRISE: u8 = 4;
    pub const TONE_SADNESS: u8 = 5;
    pub const TONE_DISGUST: u8 = 6;
    pub const TONE_ANGER: u8 = 7;
    pub const TONE_ANTICIPATION: u8 = 8;
    pub const TONE_CALM: u8 = 9;

    pub const REMOVED_NO: u8 = 0;
    pub const REMOVED_YES: u8 = 1;
}

impl Row for Writing {
    type First64 = Writing64;

    /// Zeroes the first 64 bytes, then copies the id, removed, senses, jobs, stability, language, line_fields and
    /// title into them, verbatim.
    fn materialise(&mut self) {
        self._64 = Writing64::new_zeroed();
        self._64.id = self.id;
        self._64.removed = self.removed;
        self._64.senses = self.senses;
        self._64.jobs = self.jobs;
        self._64.stability = self.stability;
        self._64.language = self.language;
        self._64.line_fields = self.line_fields;
        self._64.title = self.title;
    }

    fn first_64(&self) -> &Self::First64 {
        &self._64
    }
}

const _: () = assert!(std::mem::size_of::<Writing64>() == 64);
const _: () = assert!(std::mem::size_of::<Writing>() == 297_344);
const _: () = assert!(std::mem::offset_of!(Writing, _64) == 0);
const _: () = assert!(std::mem::offset_of!(Writing, title) == 128);
const _: () = assert!(std::mem::offset_of!(Writing, version) == 168);
const _: () = assert!(std::mem::offset_of!(Writing, changed) == 176);
const _: () = assert!(std::mem::offset_of!(Writing, created) == 184);
const _: () = assert!(std::mem::offset_of!(Writing, message) == 192);
const _: () = assert!(std::mem::offset_of!(Writing, section_slots) == 256);
const _: () = assert!(std::mem::offset_of!(Writing, line_slots) == 384);
const _: () = assert!(std::mem::offset_of!(Writing, part_slots) == 65_920);
const _: () = assert!(std::mem::offset_of!(Writing, phrase_slots) == 229_760);
const _: () = assert!(std::mem::offset_of!(Writing, note_slots) == 231_808);

impl Stored for Writing {
    const FILE: &'static str = "writing";
    const FRESH: bool = false;
    type Needs<'a> = ();

    fn after_open(_rows: &mut [Self], _needs: ()) -> Result<(), TableError> {
        Ok(())
    }
}

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Section {
    /// What it does in the writing: one of the JOB_ consts, 0 when not chosen.
    pub job: u8, // Offset 0..1 (1 byte)
    /// Whether its words stay the same each time it comes round: one of the STABILITY_ consts, 0 when not chosen.
    pub stability: u8, // Offset 1..2 (1 byte)
    /// Unused.
    pub _pad: [u8; 6], // Offset 2..8 (6 bytes)
}

impl Section {
    pub const JOB_INTRO: u8 = 1;
    pub const JOB_VERSE: u8 = 2;
    pub const JOB_PRE_CHORUS: u8 = 3;
    pub const JOB_REFRAIN: u8 = 4;
    pub const JOB_POST_CHORUS: u8 = 5;
    pub const JOB_BRIDGE: u8 = 6;
    pub const JOB_INSTRUMENTAL: u8 = 7;
    pub const JOB_OUTRO: u8 = 8;

    pub const STABILITY_STABLE: u8 = 1;
    pub const STABILITY_UNSTABLE: u8 = 2;
}

const _: () = assert!(std::mem::size_of::<Section>() == 8);

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Line {
    /// The section it is in: slot k of the writing's sections.
    pub section: u8, // Offset 0..1 (1 byte)
    /// The senses it draws on: SENSE_ consts added together, 0 for none chosen.
    pub senses: u8, // Offset 1..2 (1 byte)
    /// Whether what the speaker wants changes here: one of the NEW_BIT_ consts, 0 when not chosen.
    pub new_bit: u8, // Offset 2..3 (1 byte)
    /// The task's direction, what the speaker wants in this line: one of the TASK_DIRECTION_ consts, 0 when not chosen.
    pub task_direction: u8, // Offset 3..4 (1 byte)
    /// The task's effect on the other: one of the TASK_EFFECT_ consts, 0 when not chosen.
    pub task_effect: u8, // Offset 4..5 (1 byte)
    /// What stands in the way: one of the OBSTACLE_ consts, 0 when not chosen.
    pub obstacle: u8, // Offset 5..6 (1 byte)
    /// How what is meant relates to what is said: one of the SUBTEXT_ consts, 0 when not chosen.
    pub subtext: u8, // Offset 6..7 (1 byte)
    /// Who the line is aimed at: one of the WHO_ consts, 0 for the writing's own who.
    pub who: u8, // Offset 7..8 (1 byte)
    /// Its first word: slot k of the writing's parts.
    pub first_part: u16, // Offset 8..10 (2 bytes)
    /// How many words it has, from first_part on; 64 at most.
    pub parts: u16, // Offset 10..12 (2 bytes)
    /// The language most of its words are in, the first of them on a tie: row n of the language table.
    pub language: u32, // Offset 12..16 (4 bytes)
    /// Unused.
    pub _pad: [u8; 8], // Offset 16..24 (8 bytes)
    /// The places, from 0, of its words in another language than `language`, as text split by spaces, zero padded.
    pub underline: [u8; 32], // Offset 24..56 (32 bytes)
    /// Its words joined by spaces, zero padded, cut where a letter ends when they do not fit.
    pub text: [u8; 200], // Offset 56..256 (200 bytes)
}

impl Line {
    pub const SENSE_SIGHT: u8 = 1;
    pub const SENSE_SOUND: u8 = 2;
    pub const SENSE_SMELL: u8 = 4;
    pub const SENSE_TASTE: u8 = 8;
    pub const SENSE_TOUCH: u8 = 16;

    pub const NEW_BIT_NO: u8 = 1;
    pub const NEW_BIT_YES: u8 = 2;

    pub const TASK_DIRECTION_CLOSER: u8 = 1;
    pub const TASK_DIRECTION_APART: u8 = 2;
    pub const TASK_DIRECTION_KEEP: u8 = 3;

    pub const TASK_EFFECT_NURTURE: u8 = 1;
    pub const TASK_EFFECT_USE: u8 = 2;
    pub const TASK_EFFECT_DAMAGE: u8 = 3;

    pub const OBSTACLE_NONE: u8 = 1;
    pub const OBSTACLE_SELF: u8 = 2;
    pub const OBSTACLE_PERSON: u8 = 3;
    pub const OBSTACLE_SOCIETY: u8 = 4;
    pub const OBSTACLE_NATURE: u8 = 5;
    pub const OBSTACLE_FATE: u8 = 6;

    pub const SUBTEXT_NONE: u8 = 1;
    pub const SUBTEXT_MORE: u8 = 2;
    pub const SUBTEXT_LESS: u8 = 3;
    pub const SUBTEXT_OPPOSITE: u8 = 4;
    pub const SUBTEXT_OTHER: u8 = 5;
    pub const SUBTEXT_HIDDEN: u8 = 6;

    pub const WHO_SELF: u8 = 1;
    pub const WHO_LOVER: u8 = 2;
    pub const WHO_FAMILY: u8 = 3;
    pub const WHO_FRIEND: u8 = 4;
    pub const WHO_ENEMY: u8 = 5;
    pub const WHO_STRANGER: u8 = 6;
    pub const WHO_GROUP: u8 = 7;
    pub const WHO_HIGHER_POWER: u8 = 8;
    pub const WHO_THING: u8 = 9;
}

const _: () = assert!(std::mem::size_of::<Line>() == 256);
const _: () = assert!(std::mem::offset_of!(Line, underline) == 24);
const _: () = assert!(std::mem::offset_of!(Line, text) == 56);

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Part {
    /// The language the word is in here: row n of the language table, 0 when not chosen.
    pub language: u32, // Offset 0..4 (4 bytes)
    /// When it is sung, from the song's start; 0 when not timed.
    pub start_ms: u32, // Offset 4..8 (4 bytes)
    /// When it ends, from the song's start; 0 when not timed.
    pub end_ms: u32, // Offset 8..12 (4 bytes)
    /// Unused.
    pub _pad: [u8; 12], // Offset 12..24 (12 bytes)
    /// The word as written, zero padded.
    pub text: [u8; 56], // Offset 24..80 (56 bytes)
}

const _: () = assert!(std::mem::size_of::<Part>() == 80);
const _: () = assert!(std::mem::offset_of!(Part, text) == 24);

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Phrase {
    /// Its first word: slot k of the writing's parts.
    pub first_part: u16, // Offset 0..2 (2 bytes)
    /// Its last word: slot k of the writing's parts.
    pub last_part: u16, // Offset 2..4 (2 bytes)
    /// The language its words are in together: row n of the language table.
    pub language: u32, // Offset 4..8 (4 bytes)
    /// Whether it was taken out: one of the REMOVED_ consts.
    pub removed: u8, // Offset 8..9 (1 byte)
    /// Unused.
    pub _pad: [u8; 7], // Offset 9..16 (7 bytes)
}

impl Phrase {
    pub const REMOVED_NO: u8 = 0;
    pub const REMOVED_YES: u8 = 1;
}

const _: () = assert!(std::mem::size_of::<Phrase>() == 16);

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Note {
    /// What the author wrote about the line, as UTF-8, zero filled.
    pub text: [u8; 256], // Offset 0..256 (256 bytes)
}

const _: () = assert!(std::mem::size_of::<Note>() == 256);
