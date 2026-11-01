pub mod handle;
pub mod route;
#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct GraphListLink {
    pub id: u64,
    pub kind: u16,
    _header_pad: [u8; 6],
    pub a_id: u64,
    pub b_id: u64,
    pub link_type: u8,
    _pad: [u8; 31],
}
impl GraphListLink {
    pub const LINK_TYPE_ASSET_TYPE_TEXT_ANNOTATION_MEANING: u8 = 0;
    pub const LINK_TYPE_ASSET_TYPE_TEXT_ANNOTATION_GOAL: u8 = 1;
    pub const LINK_TYPE_MUSIC_LIST_LYRICS: u8 = 2;
    pub const LINK_TYPE_MUSIC_LIST_LINE: u8 = 3;
    pub const LINK_TYPE_ASSET_TYPE_TEXT_LYRICS: u8 = 4;
    pub const LINK_TYPE_ASSET_TYPE_TEXT_GENRE: u8 = 5;
    pub const LINK_TYPE_ASSET_TYPE_SONG_COVER: u8 = 6;
    /// a_id the carer's clock-in file, b_id the service user it is kept at
    /// each entry ends with U+001E, its fields in this order split by U+001F
    /// ```
    /// pub struct ClockIn<'a> {
    ///     pub time_ms: u64,
    ///     pub lat: Option<f64>,
    ///     pub lon: Option<f64>,
    ///     pub metres_away: Option<u64>,
    ///     pub photo_asset_id: Option<u64>,
    ///     pub client_notes: &'a str,
    ///     pub clock_in_reason: &'a str,
    ///     pub minutes_after_start: i64,
    ///     pub late_reason: &'a str,
    /// }
    /// ```
    pub const LINK_TYPE_ASSET_TYPE_TEXT_CLOCK_IN: u8 = 7;
    /// a_id the carer's clock-out file, b_id the service user it is kept at
    /// each entry ends with U+001E, its fields in this order split by U+001F
    /// ```
    /// pub struct ClockOut<'a> {
    ///     pub time_ms: u64,
    ///     pub lat: Option<f64>,
    ///     pub lon: Option<f64>,
    ///     pub metres_away: Option<u64>,
    ///     pub photo_asset_id: Option<u64>,
    ///     pub food_and_drink: &'a str,
    ///     pub client_notes: &'a str,
    ///     pub incidents: &'a str,
    ///     pub incidents_reported_to: &'a str,
    ///     pub home_left_safe: &'a str,
    ///     pub clock_out_reason: &'a str,
    ///     pub marks_noticed: &'a str,
    ///     // in the file: task1_name, task1_outcome, task1_note, task2_name, task2_outcome, task2_note, … task50_note; 150 fields one after another, empty when unused
    ///     pub tasks: [ClockOutItem<'a>; 50],
    ///     // in the file: medication1_name, medication1_outcome, medication1_note, … medication50_note; 150 fields one after another, empty when unused
    ///     pub medications: [ClockOutItem<'a>; 50],
    ///     // in the file: mark1_where, mark1_what, mark1_reported_to, … mark10_reported_to; 30 fields one after another, empty when unused
    ///     pub marks: [ClockOutMark<'a>; 10],
    ///     pub minutes_after_end: i64,
    ///     pub early_or_late_reason: &'a str,
    /// }
    /// pub struct ClockOutItem<'a> {
    ///     pub name: &'a str,
    ///     pub outcome: &'a str,
    ///     pub note: &'a str,
    /// }
    /// pub struct ClockOutMark<'a> {
    ///     pub r#where: &'a str,
    ///     pub what: &'a str,
    ///     pub reported_to: &'a str,
    /// }
    /// ```
    pub const LINK_TYPE_ASSET_TYPE_TEXT_CLOCK_OUT: u8 = 8;
    /// a_id the care plan, a text file, b_id the service user it is for
    /// plain text as written, no separators, no fields
    pub const LINK_TYPE_ASSET_TYPE_TEXT_CARE_PLAN: u8 = 9;
    /// each comment ends with U+001E, its fields in this order split by U+001F
    /// ```
    /// pub struct ChatReply<'a> {
    ///     pub time_ms: u64,
    ///     pub text: &'a str,
    ///     // in the file: photo1_asset_id, photo2_asset_id, … photo10_asset_id; 10 fields one after another, 0 when unused
    ///     pub photo_asset_ids: [u64; 10],
    ///     pub reaction: &'a str,
    ///     pub quoted_time_ms: u64,
    /// }
    /// ```
    pub const LINK_TYPE_ASSET_TYPE_TEXT_CHAT_REPLY: u8 = 10;
    /// a_id the bot user that clocks carers in, b_id 0
    pub const LINK_TYPE_USER_TYPE_CLOCK_IN: u8 = 11;
    /// a_id the bot user that clocks carers out, b_id 0
    pub const LINK_TYPE_USER_TYPE_CLOCK_OUT: u8 = 12;
    /// a_id a chat post, b_id a user invited to it, who may read and write in it like its owner
    pub const LINK_TYPE_CHAT_LIST_POST_RECIPIENT: u8 = 13;
    /// a_id an asset, b_id a user who may read its record; the client writes it after uploading
    pub const LINK_TYPE_ASSET_CAN_READ: u8 = 14;
    /// a_id a clock chat post, b_id the shift it is for
    pub const LINK_TYPE_CHAT_POST_SHIFT: u8 = 15;
    /// a_id a provider's rules text file, the whole of one provider's rota session, b_id 0
    /// the rules language, as the language file in the prompts folder defines it
    pub const LINK_TYPE_ASSET_TYPE_TEXT_ROTA_RULES: u8 = 16;
    /// a_id a provider's uploaded care workers file, b_id the rules file it feeds
    /// plain text as uploaded, no separators, no fields
    pub const LINK_TYPE_ASSET_TYPE_TEXT_ROTA_CARE_WORKER: u8 = 17;
    /// a_id a provider's uploaded service users file, b_id the rules file it feeds
    /// plain text as uploaded, no separators, no fields
    pub const LINK_TYPE_ASSET_TYPE_TEXT_ROTA_SERVICE_USER: u8 = 18;
    /// a_id the bot user that answers the rota app's chats, b_id 0
    pub const LINK_TYPE_USER_TYPE_ROTA: u8 = 19;
    /// a_id an AssetListFile row anyone may read without a login, b_id 0
    pub const LINK_TYPE_GATEKEEP_ASSET_PUBLIC: u8 = 21;
    /// a_id an AssetListFile row any logged-in user may read, b_id 0
    pub const LINK_TYPE_GATEKEEP_ASSET_LOGGED_IN: u8 = 22;
    /// a_id the provider's travel text file (one line per direction, `A to B: car N minutes, bike N minutes, walk N
    /// minutes, public transport N minutes`, written by the rota assistant from what the provider gives), b_id the
    /// rules file it belongs to
    pub const LINK_TYPE_ASSET_TYPE_TEXT_ROTA_TRAVEL: u8 = 23;
    pub const OP_NONE: u8 = 0;
    pub const OP_EQ: u8 = 1;
    pub const OP_GT: u8 = 2;
    pub const OP_GTE: u8 = 3;
    pub const OP_LT: u8 = 4;
    pub const OP_LTE: u8 = 5;
    pub const FIELD_ID: u32 = 0;
    pub const FIELD_A_ID: u32 = 1;
    pub const FIELD_B_ID: u32 = 2;
    pub const FIELD_LINK_TYPE: u32 = 3;
    pub fn passes<T: PartialOrd>(ops: u64, field: u32, actual: T, wanted: T) -> bool {
        match ((ops >> (3 * field)) & 7) as u8 {
            Self::OP_NONE => true,
            Self::OP_EQ => actual == wanted,
            Self::OP_GT => actual > wanted,
            Self::OP_GTE => actual >= wanted,
            Self::OP_LT => actual < wanted,
            Self::OP_LTE => actual <= wanted,
            _ => false,
        }
    }
    pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
        Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
            && Self::passes(ops, Self::FIELD_A_ID, self.a_id, wanted.a_id)
            && Self::passes(ops, Self::FIELD_B_ID, self.b_id, wanted.b_id)
            && Self::passes(ops, Self::FIELD_LINK_TYPE, self.link_type, wanted.link_type)
    }
    pub fn list_link(&mut self) {}
    pub fn post_list_link(&mut self) {}
    pub fn put_list_link(&mut self) {}
    pub fn patch_list_link_a_id(&mut self) {}
    pub fn patch_list_link_b_id(&mut self) {}
    pub fn patch_list_link_link_type(&mut self) {}
}
pub const KIND_GRAPH_LIST_LINK: u8 = 12;
