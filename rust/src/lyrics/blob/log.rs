use zerocopy::FromZeros;

use crate::core::table::{Row, Stored, TableError};

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Log64 {
    /// When the server wrote the row, ms since 1970 by the server clock.
    pub time: i64, // Offset 0..8   (8 bytes)
    /// This row's own id: its place in the table, from 1, given when it is written and never changed.
    pub id: u64, // Offset 8..16  (8 bytes)
    /// The writing it concerns, its id; 0 = none.
    pub writing: u64, // Offset 16..24 (8 bytes)
    /// How long it took, in ms: the answer on the server, the wait on the app.
    pub ms: u32, // Offset 24..28 (4 bytes)
    /// What happened: one of the EVENT_ consts.
    pub event: u16, // Offset 28..30 (2 bytes)
    /// The status answered, such as 200 or 412; 0 = none.
    pub status: u16, // Offset 30..32 (2 bytes)
    /// The address asked for: one of the ROUTE_ consts; 0 = none.
    pub route: u8, // Offset 32..33 (1 byte)
    /// Which side wrote it: one of the SIDE_ consts.
    pub side: u8, // Offset 33..34 (1 byte)
    /// How serious it is: one of the LEVEL_ consts, OpenTelemetry's severity numbers.
    pub level: u8, // Offset 34..35 (1 byte)
    /// The request's method: one of the METHOD_ consts; 0 = none.
    pub method: u8, // Offset 35..36 (1 byte)
    /// Why it was refused or failed: one of the REASON_ consts; 0 = none.
    pub reason: u8, // Offset 36..37 (1 byte)
    /// The screen it happened on: one of the SCREEN_ consts; 0 = none.
    pub screen: u8, // Offset 37..38 (1 byte)
    /// Unused.
    pub _pad: [u8; 2], // Offset 38..40 (2 bytes)
    /// The section, line, part or phrase slot it concerns, from 1; 0 = none.
    pub slot: u32, // Offset 40..44 (4 bytes)
    /// How many rows it concerns, such as the languages a search found; 0 = none.
    pub count: u32, // Offset 44..48 (4 bytes)
    /// The caller's address, an IPv4 address in its IPv6 form.
    pub ip: [u8; 16], // Offset 48..64 (16 bytes)
}

#[repr(C)]
#[derive(zerocopy::FromBytes, zerocopy::IntoBytes, zerocopy::KnownLayout, zerocopy::Immutable)]
pub struct Log {
    /// The first 64 bytes: copied from the fields of the same names.
    _64: Log64, // Offset 0..64    (64 bytes)
    /// This row's own id: its place in the table, from 1, given when it is written and never changed.
    pub id: u64, // Offset 64..72   (8 bytes)
    /// When the server wrote the row, ms since 1970 by the server clock.
    pub time: i64, // Offset 72..80   (8 bytes)
    /// When the app saw it happen, ms since 1970 by the device's clock; 0 on the server's own rows.
    pub sent: i64, // Offset 80..88   (8 bytes)
    /// The writing it concerns, its id; 0 = none.
    pub writing: u64, // Offset 88..96   (8 bytes)
    /// The writing's version after it, from the answer's ETag; 0 = none.
    pub version: u64, // Offset 96..104  (8 bytes)
    /// The bytes answered: the answer body's exact size; 0 when it is not known before it is sent.
    pub bytes: u64, // Offset 104..112 (8 bytes)
    /// The since asked for: rows changed at or after it, seconds since 1970; 0 = none.
    pub since: u64, // Offset 112..120 (8 bytes)
    /// How long it took, in ms: the answer on the server, the wait on the app.
    pub ms: u32, // Offset 120..124 (4 bytes)
    /// The section, line, part or phrase slot it concerns, from 1; 0 = none.
    pub slot: u32, // Offset 124..128 (4 bytes)
    /// How many rows it concerns, such as the languages a search found; 0 = none.
    pub count: u32, // Offset 128..132 (4 bytes)
    /// The skip asked for: the rows passed over before the page; 0 = none.
    pub skip: u32, // Offset 132..136 (4 bytes)
    /// What happened: one of the EVENT_ consts.
    pub event: u16, // Offset 136..138 (2 bytes)
    /// The status answered, such as 200 or 412; 0 = none.
    pub status: u16, // Offset 138..140 (2 bytes)
    /// The address asked for: one of the ROUTE_ consts; 0 = none.
    pub route: u8, // Offset 140..141 (1 byte)
    /// Which side wrote it: one of the SIDE_ consts.
    pub side: u8, // Offset 141..142 (1 byte)
    /// How serious it is: one of the LEVEL_ consts, OpenTelemetry's severity numbers.
    pub level: u8, // Offset 142..143 (1 byte)
    /// The request's method: one of the METHOD_ consts; 0 = none.
    pub method: u8, // Offset 143..144 (1 byte)
    /// Why it was refused or failed: one of the REASON_ consts; 0 = none.
    pub reason: u8, // Offset 144..145 (1 byte)
    /// The screen it happened on: one of the SCREEN_ consts; 0 = none.
    pub screen: u8, // Offset 145..146 (1 byte)
    /// The question answered or skipped: the ROUTE_ const of the field it fills; 0 = none.
    pub question: u8, // Offset 146..147 (1 byte)
    /// The answer picked: one of the ANSWER_ consts of the question's route; 0 = none.
    pub answer: u8, // Offset 147..148 (1 byte)
    /// Unused.
    pub _pad: [u8; 12], // Offset 148..160 (12 bytes)
    /// The caller's address, an IPv4 address in its IPv6 form.
    pub ip: [u8; 16], // Offset 160..176 (16 bytes)
    /// Unused.
    pub _pad_2: [u8; 80], // Offset 176..256 (80 bytes)
}

impl Log {
    pub const SIDE_SERVER: u8 = 1;
    pub const SIDE_APP: u8 = 2;

    pub const LEVEL_INFO: u8 = 9;
    pub const LEVEL_WARN: u8 = 13;
    pub const LEVEL_ERROR: u8 = 17;

    // The server's events.
    pub const EVENT_REQUEST: u16 = 1;
    // The app's events.
    pub const EVENT_SCREEN_OPENED: u16 = 100;
    pub const EVENT_WRITING_ADDED: u16 = 101;
    pub const EVENT_WRITING_OPENED: u16 = 102;
    pub const EVENT_WRITING_FINISHED: u16 = 103;
    pub const EVENT_ANSWER_PICKED: u16 = 105;
    pub const EVENT_WORD_LANGUAGE_SET: u16 = 106;
    pub const EVENT_WRITING_LANGUAGE_SET: u16 = 107;
    pub const EVENT_CHANGES_DROPPED: u16 = 108;
    pub const EVENT_WRITING_RELOADED: u16 = 109;
    pub const EVENT_WORD_TOO_LONG: u16 = 110;
    pub const EVENT_LANGUAGE_PICKED: u16 = 111;
    pub const EVENT_QUESTION_SKIPPED: u16 = 112;

    pub const SCREEN_LYRICS: u8 = 1;
    pub const SCREEN_WRITE: u8 = 2;
    pub const SCREEN_LANGUAGE: u8 = 3;
    pub const SCREEN_LINE: u8 = 5;

    pub const METHOD_OTHER: u8 = 1;
    pub const METHOD_GET: u8 = 2;
    pub const METHOD_POST: u8 = 3;
    pub const METHOD_PATCH: u8 = 4;
    pub const METHOD_PUT: u8 = 5;
    pub const METHOD_DELETE: u8 = 6;
    pub const METHOD_HEAD: u8 = 7;
    pub const METHOD_OPTIONS: u8 = 8;

    pub const ROUTE_OTHER: u8 = 1;
    pub const ROUTE_SCREEN: u8 = 2;
    pub const ROUTE_FILE: u8 = 3;
    pub const ROUTE_WRITINGS: u8 = 4;
    pub const ROUTE_WORDS: u8 = 5;
    pub const ROUTE_LANGUAGES: u8 = 6;
    pub const ROUTE_LOGS: u8 = 7;
    pub const ROUTE_SECTIONS: u8 = 8;
    pub const ROUTE_LINES: u8 = 9;
    pub const ROUTE_PARTS: u8 = 10;
    pub const ROUTE_PHRASES: u8 = 11;
    pub const ROUTE_POINT_OF_VIEW: u8 = 12;
    pub const ROUTE_WHO: u8 = 13;
    pub const ROUTE_WHEN: u8 = 14;
    pub const ROUTE_PLACE: u8 = 15;
    pub const ROUTE_WANT_DIRECTION: u8 = 16;
    pub const ROUTE_WANT_EFFECT: u8 = 17;
    pub const ROUTE_AUDIENCE: u8 = 18;
    pub const ROUTE_INSIGHT: u8 = 19;
    pub const ROUTE_RESPONSE: u8 = 20;
    pub const ROUTE_TONE: u8 = 21;
    pub const ROUTE_REMOVED: u8 = 22;
    pub const ROUTE_TITLE: u8 = 23;
    pub const ROUTE_MESSAGE: u8 = 24;
    pub const ROUTE_SENSES: u8 = 25;
    pub const ROUTE_JOBS: u8 = 26;
    pub const ROUTE_STABILITY: u8 = 27;
    pub const ROUTE_LANGUAGE: u8 = 28;
    pub const ROUTE_SECTION_JOB: u8 = 29;
    pub const ROUTE_SECTION_STABILITY: u8 = 30;
    pub const ROUTE_LINE_SENSES: u8 = 31;
    pub const ROUTE_LINE_NEW_BIT: u8 = 32;
    pub const ROUTE_LINE_TASK_DIRECTION: u8 = 33;
    pub const ROUTE_LINE_TASK_EFFECT: u8 = 34;
    pub const ROUTE_LINE_OBSTACLE: u8 = 35;
    pub const ROUTE_LINE_SUBTEXT: u8 = 36;
    pub const ROUTE_LINE_WHO: u8 = 37;
    pub const ROUTE_LINE_TEXT: u8 = 38;
    pub const ROUTE_LINE_UNDERLINE: u8 = 39;
    pub const ROUTE_LINE_LANGUAGE: u8 = 40;
    pub const ROUTE_PART_LANGUAGE: u8 = 41;
    pub const ROUTE_PHRASE_REMOVED: u8 = 42;
    pub const ROUTE_PART_START_MS: u8 = 43;
    pub const ROUTE_PART_END_MS: u8 = 44;
    pub const ROUTE_WRITING_SONG: u8 = 45;
    pub const ROUTE_NOTES: u8 = 46;
    pub const ROUTE_LINE_NOTE: u8 = 47;

    pub const REASON_OTHER: u8 = 1;
    pub const REASON_NO_LOGIN: u8 = 2;
    pub const REASON_STALE_VERSION: u8 = 3;
    pub const REASON_NO_WRITING: u8 = 4;
    pub const REASON_NO_LANGUAGE: u8 = 5;
    pub const REASON_NO_FILE: u8 = 6;
    pub const REASON_NO_SECTION: u8 = 7;
    pub const REASON_NO_LINE: u8 = 8;
    pub const REASON_NO_PART: u8 = 9;
    pub const REASON_NO_PHRASE: u8 = 10;
    pub const REASON_NOT_WHOLE_ROWS: u8 = 11;
    pub const REASON_NO_ROOM: u8 = 12;
    pub const REASON_MORE_THAN_SLOTS: u8 = 13;
    pub const REASON_WRITING_HELD: u8 = 14;
    pub const REASON_TABLE_LOCKED: u8 = 15;
    pub const REASON_UNREADABLE: u8 = 16;
    pub const REASON_NOT_ADDED: u8 = 17;
    pub const REASON_WENT_MISSING: u8 = 18;
    pub const REASON_NOT_SENT: u8 = 19;
    pub const REASON_SCREEN_NOT_READ: u8 = 20;
    pub const REASON_BAD_ADDRESS: u8 = 21;
    pub const REASON_BAD_QUERY: u8 = 22;
    pub const REASON_BODY_NOT_READ: u8 = 23;
    pub const REASON_WRONG_METHOD: u8 = 24;
    pub const REASON_NO_KEY: u8 = 25;
    pub const REASON_NO_LYRICS: u8 = 27;
    pub const REASON_HAS_WORDS: u8 = 28;
    pub const REASON_NO_TIMES: u8 = 29;
    pub const REASON_TAG_UNREADABLE: u8 = 30;

    // The answers, one set per question, named by its ROUTE_ const: the same values its field takes in line.rs,
    // section.rs and writing.rs.
    pub const ANSWER_LINE_TASK_DIRECTION_CLOSER: u8 = 1;
    pub const ANSWER_LINE_TASK_DIRECTION_APART: u8 = 2;
    pub const ANSWER_LINE_TASK_DIRECTION_KEEP: u8 = 3;
    pub const ANSWER_LINE_TASK_EFFECT_NURTURE: u8 = 1;
    pub const ANSWER_LINE_TASK_EFFECT_USE: u8 = 2;
    pub const ANSWER_LINE_TASK_EFFECT_DAMAGE: u8 = 3;
    pub const ANSWER_LINE_SUBTEXT_NONE: u8 = 1;
    pub const ANSWER_LINE_SUBTEXT_MORE: u8 = 2;
    pub const ANSWER_LINE_SUBTEXT_LESS: u8 = 3;
    pub const ANSWER_LINE_SUBTEXT_OPPOSITE: u8 = 4;
    pub const ANSWER_LINE_SUBTEXT_OTHER: u8 = 5;
    pub const ANSWER_LINE_SUBTEXT_HIDDEN: u8 = 6;
    pub const ANSWER_LINE_OBSTACLE_NONE: u8 = 1;
    pub const ANSWER_LINE_OBSTACLE_SELF: u8 = 2;
    pub const ANSWER_LINE_OBSTACLE_PERSON: u8 = 3;
    pub const ANSWER_LINE_OBSTACLE_SOCIETY: u8 = 4;
    pub const ANSWER_LINE_OBSTACLE_NATURE: u8 = 5;
    pub const ANSWER_LINE_OBSTACLE_FATE: u8 = 6;
    pub const ANSWER_LINE_NEW_BIT_NO: u8 = 1;
    pub const ANSWER_LINE_NEW_BIT_YES: u8 = 2;
    pub const ANSWER_LINE_WHO_SELF: u8 = 1;
    pub const ANSWER_LINE_WHO_LOVER: u8 = 2;
    pub const ANSWER_LINE_WHO_FAMILY: u8 = 3;
    pub const ANSWER_LINE_WHO_FRIEND: u8 = 4;
    pub const ANSWER_LINE_WHO_ENEMY: u8 = 5;
    pub const ANSWER_LINE_WHO_STRANGER: u8 = 6;
    pub const ANSWER_LINE_WHO_GROUP: u8 = 7;
    pub const ANSWER_LINE_WHO_HIGHER_POWER: u8 = 8;
    pub const ANSWER_LINE_WHO_THING: u8 = 9;
    pub const ANSWER_SECTION_JOB_INTRO: u8 = 1;
    pub const ANSWER_SECTION_JOB_VERSE: u8 = 2;
    pub const ANSWER_SECTION_JOB_PRE_CHORUS: u8 = 3;
    pub const ANSWER_SECTION_JOB_REFRAIN: u8 = 4;
    pub const ANSWER_SECTION_JOB_POST_CHORUS: u8 = 5;
    pub const ANSWER_SECTION_JOB_BRIDGE: u8 = 6;
    pub const ANSWER_SECTION_JOB_INSTRUMENTAL: u8 = 7;
    pub const ANSWER_SECTION_JOB_OUTRO: u8 = 8;
    pub const ANSWER_SECTION_STABILITY_STABLE: u8 = 1;
    pub const ANSWER_SECTION_STABILITY_UNSTABLE: u8 = 2;
    pub const ANSWER_POINT_OF_VIEW_FIRST: u8 = 1;
    pub const ANSWER_POINT_OF_VIEW_SECOND: u8 = 2;
    pub const ANSWER_POINT_OF_VIEW_THIRD: u8 = 3;
    pub const ANSWER_POINT_OF_VIEW_DIRECT_ADDRESS: u8 = 4;
    pub const ANSWER_POINT_OF_VIEW_MIXED: u8 = 5;
    pub const ANSWER_WHO_SELF: u8 = 1;
    pub const ANSWER_WHO_LOVER: u8 = 2;
    pub const ANSWER_WHO_FAMILY: u8 = 3;
    pub const ANSWER_WHO_FRIEND: u8 = 4;
    pub const ANSWER_WHO_ENEMY: u8 = 5;
    pub const ANSWER_WHO_STRANGER: u8 = 6;
    pub const ANSWER_WHO_GROUP: u8 = 7;
    pub const ANSWER_WHO_HIGHER_POWER: u8 = 8;
    pub const ANSWER_WHO_THING: u8 = 9;
    pub const ANSWER_WANT_DIRECTION_CLOSER: u8 = 1;
    pub const ANSWER_WANT_DIRECTION_APART: u8 = 2;
    pub const ANSWER_WANT_DIRECTION_KEEP: u8 = 3;
    pub const ANSWER_WANT_EFFECT_NURTURE: u8 = 1;
    pub const ANSWER_WANT_EFFECT_USE: u8 = 2;
    pub const ANSWER_WANT_EFFECT_DAMAGE: u8 = 3;
    pub const ANSWER_TONE_JOY: u8 = 1;
    pub const ANSWER_TONE_TRUST: u8 = 2;
    pub const ANSWER_TONE_FEAR: u8 = 3;
    pub const ANSWER_TONE_SURPRISE: u8 = 4;
    pub const ANSWER_TONE_SADNESS: u8 = 5;
    pub const ANSWER_TONE_DISGUST: u8 = 6;
    pub const ANSWER_TONE_ANGER: u8 = 7;
    pub const ANSWER_TONE_ANTICIPATION: u8 = 8;
    pub const ANSWER_TONE_CALM: u8 = 9;
    pub const ANSWER_WHEN_PAST: u8 = 1;
    pub const ANSWER_WHEN_PRESENT: u8 = 2;
    pub const ANSWER_WHEN_FUTURE: u8 = 3;
    pub const ANSWER_WHEN_TIMELESS: u8 = 4;
    pub const ANSWER_PLACE_HOME: u8 = 1;
    pub const ANSWER_PLACE_PUBLIC: u8 = 2;
    pub const ANSWER_PLACE_NATURE: u8 = 3;
    pub const ANSWER_PLACE_MOVING: u8 = 4;
    pub const ANSWER_PLACE_IMAGINED: u8 = 5;
    pub const ANSWER_PLACE_NONE: u8 = 6;
    pub const ANSWER_AUDIENCE_SELF: u8 = 1;
    pub const ANSWER_AUDIENCE_ONE_PERSON: u8 = 2;
    pub const ANSWER_AUDIENCE_CIRCLE: u8 = 3;
    pub const ANSWER_AUDIENCE_PUBLIC: u8 = 4;
    pub const ANSWER_INSIGHT_LIVED_IT: u8 = 1;
    pub const ANSWER_INSIGHT_FEARS_IT: u8 = 2;
    pub const ANSWER_INSIGHT_WANTS_IT: u8 = 3;
    pub const ANSWER_INSIGHT_DENIES_IT: u8 = 4;
    pub const ANSWER_INSIGHT_NEVER_KNEW_IT: u8 = 5;
    pub const ANSWER_RESPONSE_THINK: u8 = 1;
    pub const ANSWER_RESPONSE_FEEL: u8 = 2;
    pub const ANSWER_RESPONSE_DO: u8 = 3;
}

impl Row for Log {
    type First64 = Log64;

    /// Zeroes the first 64 bytes, then copies into them the fields of the same names, verbatim.
    fn materialise(&mut self) {
        self._64 = Log64::new_zeroed();
        self._64.time = self.time;
        self._64.id = self.id;
        self._64.writing = self.writing;
        self._64.ms = self.ms;
        self._64.event = self.event;
        self._64.status = self.status;
        self._64.route = self.route;
        self._64.side = self.side;
        self._64.level = self.level;
        self._64.method = self.method;
        self._64.reason = self.reason;
        self._64.screen = self.screen;
        self._64.slot = self.slot;
        self._64.count = self.count;
        self._64.ip = self.ip;
    }

    fn first_64(&self) -> &Self::First64 {
        &self._64
    }
}

const _: () = assert!(std::mem::size_of::<Log>() == 256);
const _: () = assert!(std::mem::offset_of!(Log, _64) == 0);

impl Stored for Log {
    const FILE: &'static str = "log";
    const FRESH: bool = false;
    type Needs<'a> = ();

    fn after_open(_rows: &mut [Self], _needs: ()) -> Result<(), TableError> {
        Ok(())
    }
}
