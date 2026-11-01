use crate::asset::list_file::AssetListFile;
use crate::asset::list_file::KIND_ASSET_LIST_FILE;
use crate::chat::list_post::ChatListPost;
use crate::chat::list_post::KIND_CHAT_LIST_POST;
use crate::chat::list_reply::ChatListReply;
use crate::chat::list_reply::KIND_CHAT_LIST_REPLY;
use crate::db_service::DbService;
use crate::graph::list_link::GraphListLink;
use crate::graph::list_link::KIND_GRAPH_LIST_LINK;
use crate::id_service::IdService;
use crate::user::list_id::KIND_USER_LIST_ID;
use crate::user::list_id::UserListId;
use std::fmt::Write;
pub const DAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];
const DAY_WORDS: [&str; 7] = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
pub const PARTS: [&str; 5] = ["morning", "lunch", "tea", "evening", "night"];
const PART_TAILS: [&str; 5] = [" morning", " lunch", " tea", " evening", " night"];
const TRANSPORTS: [&str; 4] = ["public transport", "car", "scooter", "bike"];
const GENDERS: [&str; 2] = ["female", "male"];
pub const BLOCKS: usize = 4;
pub const MAX_USERS: usize = 128;
pub const MAX_STAFF: usize = 64;
pub const MAX_LINES: usize = 512;
pub const MAX_NAMES: usize = 8192;
pub const MAX_FIXED: usize = 256;
pub const MAX_PAIRS: usize = 256;
pub const MAX_PLACES: usize = MAX_STAFF + MAX_USERS;
pub const MAX_CALLS: usize = MAX_LINES + BLOCKS * MAX_USERS;
const ABSENT: u16 = u16::MAX;
const RULE_COVER: usize = 0;
const RULE_PARTIAL: usize = 1;
const RULE_START: usize = 2;
const RULE_IDEAL: usize = 3;
const RULE_LATENESS: usize = 4;
const RULE_LEAVING: usize = 5;
const RULE_PERMISSION: usize = 6;
const RULE_PAIRS: usize = 7;
const RULE_TRAVEL: usize = 8;
const RULE_TAXI: usize = 9;
const RULE_LIFT: usize = 10;
const RULE_FIRST: usize = 11;
const RULE_SAME: usize = 12;
const RULE_ONE: usize = 13;
const RULE_BREAK: usize = 14;
const RULE_NIGHT: usize = 15;
const RULE_STRETCH: usize = 16;
const RULE_FIXED: usize = 17;
const RULE_GOAL: usize = 18;
const RULE_COUNT: usize = 19;
const RULE_NAMES: [&str; RULE_COUNT] = [
    "Cover",
    "Partial double-up",
    "Start",
    "Ideal start",
    "Lateness",
    "Leaving early",
    "Permission",
    "Pairs",
    "Travel",
    "Taxi",
    "Lift",
    "First call",
    "Same service user",
    "One at a time",
    "Break",
    "Night rest",
    "Longest stretch",
    "Fixed",
    "Goal",
];
const RULE_LOWER: [&str; RULE_COUNT] = [
    "cover",
    "partial double-up",
    "start",
    "ideal start",
    "lateness",
    "leaving early",
    "permission",
    "pairs",
    "travel",
    "taxi",
    "lift",
    "first call",
    "same service user",
    "one at a time",
    "break",
    "night rest",
    "longest stretch",
    "fixed",
    "goal",
];
const RULE_KEYS: [[&str; 4]; RULE_COUNT] = [
    ["cover", "", "", ""],
    ["partial", "double-up", "", ""],
    ["start", "", "", ""],
    ["ideal", "start", "", ""],
    ["lateness", "", "", ""],
    ["leaving", "early", "", ""],
    ["permission", "", "", ""],
    ["pairs", "", "", ""],
    ["travel", "", "", ""],
    ["taxi", "", "", ""],
    ["lift", "", "", ""],
    ["first", "call", "", ""],
    ["same", "service", "user", ""],
    ["one", "at", "a", "time"],
    ["break", "", "", ""],
    ["night", "rest", "", ""],
    ["longest", "stretch", "", ""],
    ["fixed", "", "", ""],
    ["goal", "lowest", "cost", ""],
];
const PATTERN_NONE: u8 = 0;
const PATTERN_COUNT: u8 = 1;
const PATTERN_MINUTES: u8 = 2;
const PATTERN_HOURS: u8 = 3;
const PATTERN_HOURS_WITHOUT_HOURS: u8 = 4;
const RULE_PATTERNS: [u8; RULE_COUNT] = [
    PATTERN_COUNT,
    PATTERN_COUNT,
    PATTERN_COUNT,
    PATTERN_COUNT,
    PATTERN_COUNT,
    PATTERN_COUNT,
    PATTERN_NONE,
    PATTERN_NONE,
    PATTERN_COUNT,
    PATTERN_COUNT,
    PATTERN_NONE,
    PATTERN_NONE,
    PATTERN_MINUTES,
    PATTERN_NONE,
    PATTERN_NONE,
    PATTERN_HOURS,
    PATTERN_HOURS_WITHOUT_HOURS,
    PATTERN_NONE,
    PATTERN_NONE,
];
const CORE: [usize; 9] = [
    RULE_COVER,
    RULE_START,
    RULE_LATENESS,
    RULE_PERMISSION,
    RULE_TRAVEL,
    RULE_FIRST,
    RULE_ONE,
    RULE_FIXED,
    RULE_GOAL,
];
const RULE_NUMBERS: [(usize, &str, &str); 11] = [
    (RULE_COVER, "cost_missing", ""),
    (RULE_PARTIAL, "cost_partial", ""),
    (RULE_START, "cost_outside", ""),
    (RULE_IDEAL, "cost_ideal", ""),
    (RULE_LATENESS, "cost_late", ""),
    (RULE_LEAVING, "cost_early", ""),
    (RULE_TRAVEL, "cost_travel", ""),
    (RULE_TAXI, "cost_taxi", ""),
    (RULE_SAME, "gap_same_user", ""),
    (RULE_NIGHT, "night_rest_hours", ""),
    (RULE_STRETCH, "stretch_hours", "rest_hours"),
];
const FLAGS: [(usize, &str); 3] = [
    (RULE_PAIRS, "rule_pairs"),
    (RULE_LIFT, "rule_lift"),
    (RULE_BREAK, "rule_break"),
];
pub const KIND_NAME: u8 = 0;
pub const KIND_COUNT: u8 = 1;
pub const KIND_TIME: u8 = 2;
pub const KIND_LENGTH: u8 = 3;
pub const KIND_DECIMAL: u8 = 4;
pub const KIND_WORD: u8 = 5;
pub const KIND_DOTS: u8 = 6;
pub const KIND_LBRACE: u8 = 7;
pub const KIND_RBRACE: u8 = 8;
pub const KIND_COLON: u8 = 9;
pub const KIND_COMMA: u8 = 10;
pub const KIND_SEMI: u8 = 11;
pub const KIND_NEWLINE: u8 = 12;
pub const KIND_END: u8 = 13;
const KIND_TEXTS: [&str; 14] = [
    "a name in quotes",
    "a count",
    "a time hh:mm",
    "a length such as 45m or 6h30m",
    "a decimal such as 51.43",
    "a word",
    "\"..\"",
    "\"{\"",
    "\"}\"",
    "\":\"",
    "\",\"",
    "\";\"",
    "end of line",
    "end of file",
];
#[derive(Clone, Copy)]
pub struct Token {
    pub kind: u8,
    pub start: usize,
    pub end: usize,
    pub value: u32,
    pub decimal: f64,
    pub line: u32,
    pub column: u32,
    pub next: usize,
}
#[derive(Clone, Copy)]
pub enum Show {
    Nothing,
    Kind(u8),
    Static(&'static str),
    Plain(&'static str),
    Quoted(usize, usize),
    Raw(usize, usize),
    Day(u8),
}
pub const WHERE_BARE: u8 = 0;
pub const WHERE_FILE: u8 = 1;
pub const WHERE_LINE: u8 = 2;
#[derive(Clone, Copy)]
pub struct Refused {
    pub place: u8,
    pub line: u32,
    pub column: u32,
    pub head: &'static str,
    pub a: Show,
    pub middle: &'static str,
    pub b: Show,
    pub tail: &'static str,
}
#[derive(Clone, Copy)]
pub struct Permitted {
    pub given: bool,
    pub all: bool,
    pub first: u16,
    pub count: u16,
}
#[derive(Clone, Copy)]
pub struct User {
    pub name: (usize, usize),
    pub located: bool,
    pub postcode: (usize, usize),
    pub coordinates: bool,
    pub lat: f64,
    pub long: f64,
    pub distinct: Option<u32>,
    pub per_carer: Option<u32>,
    pub permitted: Permitted,
    pub hours: Option<(u32, u32)>,
    pub cover: Option<(u32, u32, u32)>,
    pub first_line: u16,
    pub line_count: u16,
}
#[derive(Clone, Copy)]
pub struct Line {
    pub user: u16,
    pub part: u8,
    pub days: u8,
    pub carers: u32,
    pub length: u32,
    pub earliest: u32,
    pub latest: u32,
    pub ideal: Option<u32>,
    pub from: Option<u32>,
    pub to: Option<u32>,
    pub weight: u32,
    pub late: u32,
    pub early: u32,
    pub early_carers: u32,
    pub gender: Option<u8>,
    pub permitted: Permitted,
}
#[derive(Clone, Copy)]
pub struct Staff {
    pub name: (usize, usize),
    pub located: bool,
    pub postcode: (usize, usize),
    pub coordinates: bool,
    pub lat: f64,
    pub long: f64,
    pub gender_given: bool,
    pub gender: u8,
    pub transport_given: bool,
    pub transport: u8,
    pub rest: Option<(u32, u32)>,
    pub works_given: bool,
    pub works: [u8; 7],
    pub works_with: Permitted,
    pub first_fixed: u16,
    pub fixed_count: u16,
    pub avoid_minutes: u32,
    pub avoid_travel: u32,
    pub travel_at_most_name: (usize, usize),
    pub travel_at_most: u16,
}
#[derive(Clone, Copy)]
pub struct Fixed {
    pub day: u8,
    pub part: u8,
    pub user: (usize, usize),
    pub start: u32,
}
pub struct Rules<'a> {
    pub text: &'a [u8],
    pub provider: (usize, usize),
    pub present: [bool; RULE_COUNT],
    pub numbers: [[u32; 2]; RULE_COUNT],
    pub pairing: bool,
    pub solve: u8,
    pub users: [User; MAX_USERS],
    pub user_count: usize,
    pub staffs: [Staff; MAX_STAFF],
    pub staff_count: usize,
    pub lines: [Line; MAX_LINES],
    pub line_count: usize,
    pub names: [(usize, usize); MAX_NAMES],
    pub name_count: usize,
    pub fixed: [Fixed; MAX_FIXED],
    pub fixed_count: usize,
    pub pairs: [((usize, usize), (usize, usize)); MAX_PAIRS],
    pub pair_count: usize,
}
const EMPTY_PERMITTED: Permitted = Permitted {
    given: false,
    all: false,
    first: 0,
    count: 0,
};
const EMPTY_USER: User = User {
    name: (0, 0),
    located: false,
    postcode: (0, 0),
    coordinates: false,
    lat: 0.0,
    long: 0.0,
    distinct: None,
    per_carer: None,
    permitted: EMPTY_PERMITTED,
    hours: None,
    cover: None,
    first_line: 0,
    line_count: 0,
};
const EMPTY_LINE: Line = Line {
    user: 0,
    part: 0,
    days: 0,
    carers: 0,
    length: 0,
    earliest: 0,
    latest: 0,
    ideal: None,
    from: None,
    to: None,
    weight: 0,
    late: 0,
    early: 0,
    early_carers: 0,
    gender: None,
    permitted: EMPTY_PERMITTED,
};
const EMPTY_STAFF: Staff = Staff {
    name: (0, 0),
    located: false,
    postcode: (0, 0),
    coordinates: false,
    lat: 0.0,
    long: 0.0,
    gender_given: false,
    gender: 0,
    transport_given: false,
    transport: 0,
    rest: None,
    works_given: false,
    works: [0; 7],
    works_with: EMPTY_PERMITTED,
    first_fixed: 0,
    fixed_count: 0,
    avoid_minutes: 0,
    avoid_travel: 0,
    travel_at_most_name: (0, 0),
    travel_at_most: 0,
};
const EMPTY_FIXED: Fixed = Fixed {
    day: 0,
    part: 0,
    user: (0, 0),
    start: 0,
};
pub struct Reader<'a> {
    pub text: &'a [u8],
    pub at: usize,
    pub line: u32,
    pub column: u32,
    pub carer_refs: [(usize, usize, u32, u32); MAX_NAMES],
    pub carer_ref_count: usize,
    pub user_refs: [(usize, usize, u32, u32); MAX_FIXED],
    pub user_ref_count: usize,
}
mod refuse_at;
use self::refuse_at::refuse_at;
mod refuse_file;
use self::refuse_file::refuse_file;
mod refuse_bare;
use self::refuse_bare::refuse_bare;
pub mod text_of;
pub use self::text_of::text_of;
pub mod write_show;
pub use self::write_show::write_show;
pub mod write_refusal;
pub use self::write_refusal::write_refusal;
mod length_value;
use self::length_value::length_value;
mod show_of;
use self::show_of::show_of;
mod is_blank;
use self::is_blank::is_blank;
mod chars_in;
use self::chars_in::chars_in;
impl<'a> Reader<'a> {
    pub fn new(text: &'a [u8]) -> Reader<'a> {
        Reader {
            text,
            at: 0,
            line: 1,
            column: 1,
            carer_refs: [(0, 0, 0, 0); MAX_NAMES],
            carer_ref_count: 0,
            user_refs: [(0, 0, 0, 0); MAX_FIXED],
            user_ref_count: 0,
        }
    }
    fn scan(
        &self,
        from: usize,
        mut line: u32,
        mut column: u32,
    ) -> Result<(Token, u32, u32), Refused> {
        let text = self.text;
        let mut at = from;
        loop {
            if at >= text.len() {
                let last_line_start = match text.iter().rposition(|&b| b == b'\n' || b == b'\r') {
                    Some(newline) => newline + 1,
                    None => 0,
                };
                if at == text.len()
                    && !text.is_empty()
                    && text[text.len() - 1] != b'\n'
                    && text[text.len() - 1] != b'\r'
                    && !is_blank(&text[last_line_start..])
                {
                    return Ok((
                        Token {
                            kind: KIND_NEWLINE,
                            start: at,
                            end: at,
                            value: 0,
                            decimal: 0.0,
                            line,
                            column,
                            next: at + 1,
                        },
                        line,
                        column,
                    ));
                }
                let end_line = match (text.is_empty(), text.last()) {
                    (true, _) => 1,
                    (false, Some(b'\n')) | (false, Some(b'\r')) => line,
                    (false, _) => line + 1,
                };
                return Ok((
                    Token {
                        kind: KIND_END,
                        start: text.len(),
                        end: text.len(),
                        value: 0,
                        decimal: 0.0,
                        line: end_line,
                        column: 1,
                        next: text.len() + 1,
                    },
                    line,
                    column,
                ));
            }
            let byte = text[at];
            if byte == b'\n' || byte == b'\r' {
                let line_start = match text[..at].iter().rposition(|&b| b == b'\n' || b == b'\r') {
                    Some(newline) => newline + 1,
                    None => 0,
                };
                let blank = is_blank(&text[line_start..at]);
                let token_line = line;
                let token_column = column;
                let width = match byte == b'\r' && at + 1 < text.len() && text[at + 1] == b'\n' {
                    true => 2,
                    false => 1,
                };
                line += 1;
                column = 1;
                at += width;
                if blank {
                    continue;
                }
                return Ok((
                    Token {
                        kind: KIND_NEWLINE,
                        start: at - width,
                        end: at - width,
                        value: 0,
                        decimal: 0.0,
                        line: token_line,
                        column: token_column,
                        next: at,
                    },
                    line,
                    column,
                ));
            }
            if byte == b' ' || byte == b'\t' {
                at += 1;
                column += 1;
                continue;
            }
            let start_column = column;
            if byte == b'"' {
                let mut end = at + 1;
                while end < text.len() && text[end] != b'"' && text[end] != b'\n' {
                    end += 1;
                }
                if end >= text.len() || text[end] != b'"' {
                    return Err(refuse_at(
                        line,
                        start_column,
                        "a name without its closing quote",
                        Show::Nothing,
                        "",
                        Show::Nothing,
                    ));
                }
                let chars = text[at..=end]
                    .iter()
                    .filter(|&&b| (b & 0xC0) != 0x80)
                    .count() as u32;
                return Ok((
                    Token {
                        kind: KIND_NAME,
                        start: at + 1,
                        end,
                        value: 0,
                        decimal: 0.0,
                        line,
                        column: start_column,
                        next: end + 1,
                    },
                    line,
                    column + chars,
                ));
            }
            if byte.is_ascii_digit()
                || (byte == b'-' && at + 1 < text.len() && text[at + 1].is_ascii_digit())
            {
                let mut end = at + 1;
                while end < text.len()
                    && (text[end].is_ascii_digit()
                        || text[end] == b':'
                        || text[end] == b'h'
                        || text[end] == b'm'
                        || (text[end] == b'.'
                            && end + 1 < text.len()
                            && text[end + 1].is_ascii_digit()))
                {
                    end += 1;
                }
                let word = &text[at..end];
                let chars = (end - at) as u32;
                if word.iter().all(|b| b.is_ascii_digit()) {
                    let mut value = 0u32;
                    for &b in word {
                        value = value.saturating_mul(10).saturating_add(u32::from(b - b'0'));
                    }
                    return Ok((
                        Token {
                            kind: KIND_COUNT,
                            start: at,
                            end,
                            value,
                            decimal: 0.0,
                            line,
                            column: start_column,
                            next: end,
                        },
                        line,
                        column + chars,
                    ));
                }
                let dots = word.iter().filter(|&&b| b == b'.').count();
                let stripped = match word.first() {
                    Some(b'-') => &word[1..],
                    _ => word,
                };
                if dots == 1
                    && stripped.iter().any(|b| b.is_ascii_digit())
                    && stripped.iter().all(|&b| b.is_ascii_digit() || b == b'.')
                    && word.last() != Some(&b'.')
                {
                    let decimal = match std::str::from_utf8(word) {
                        Ok(digits) => match digits.parse::<f64>() {
                            Ok(decimal) => decimal,
                            Err(_) => {
                                return Err(refuse_at(
                                    line,
                                    start_column,
                                    "not a count, a time hh:mm, a length or a decimal: ",
                                    Show::Raw(at, end),
                                    "",
                                    Show::Nothing,
                                ));
                            }
                        },
                        Err(_) => {
                            return Err(refuse_at(
                                line,
                                start_column,
                                "not a count, a time hh:mm, a length or a decimal: ",
                                Show::Raw(at, end),
                                "",
                                Show::Nothing,
                            ));
                        }
                    };
                    return Ok((
                        Token {
                            kind: KIND_DECIMAL,
                            start: at,
                            end,
                            value: 0,
                            decimal,
                            line,
                            column: start_column,
                            next: end,
                        },
                        line,
                        column + chars,
                    ));
                }
                if word.iter().filter(|&&b| b == b':').count() == 1 {
                    if let Some(colon) = word.iter().position(|&b| b == b':') {
                        let (hours, mins) = (&word[..colon], &word[colon + 1..]);
                        if hours.len() == 2
                            && mins.len() == 2
                            && hours.iter().all(|b| b.is_ascii_digit())
                            && mins.iter().all(|b| b.is_ascii_digit())
                        {
                            let h = u32::from(hours[0] - b'0') * 10 + u32::from(hours[1] - b'0');
                            let m = u32::from(mins[0] - b'0') * 10 + u32::from(mins[1] - b'0');
                            if h < 24 && m < 60 {
                                return Ok((
                                    Token {
                                        kind: KIND_TIME,
                                        start: at,
                                        end,
                                        value: h * 60 + m,
                                        decimal: 0.0,
                                        line,
                                        column: start_column,
                                        next: end,
                                    },
                                    line,
                                    column + chars,
                                ));
                            }
                        }
                    }
                }
                if let Some(mins) = length_value(word) {
                    return Ok((
                        Token {
                            kind: KIND_LENGTH,
                            start: at,
                            end,
                            value: mins,
                            decimal: 0.0,
                            line,
                            column: start_column,
                            next: end,
                        },
                        line,
                        column + chars,
                    ));
                }
                return Err(refuse_at(
                    line,
                    start_column,
                    "not a count, a time hh:mm, a length or a decimal: ",
                    Show::Raw(at, end),
                    "",
                    Show::Nothing,
                ));
            }
            if byte.is_ascii_alphabetic() || byte >= 0x80 {
                let mut end = at + 1;
                while end < text.len()
                    && (text[end].is_ascii_alphabetic()
                        || text[end] == b'_'
                        || text[end] == b'-'
                        || text[end] >= 0x80)
                {
                    end += 1;
                }
                return Ok((
                    Token {
                        kind: KIND_WORD,
                        start: at,
                        end,
                        value: 0,
                        decimal: 0.0,
                        line,
                        column: start_column,
                        next: end,
                    },
                    line,
                    column + chars_in(&text[at..end]),
                ));
            }
            if byte == b'.' && at + 1 < text.len() && text[at + 1] == b'.' {
                return Ok((
                    Token {
                        kind: KIND_DOTS,
                        start: at,
                        end: at + 2,
                        value: 0,
                        decimal: 0.0,
                        line,
                        column: start_column,
                        next: at + 2,
                    },
                    line,
                    column + 2,
                ));
            }
            let kind = match byte {
                b'{' => KIND_LBRACE,
                b'}' => KIND_RBRACE,
                b':' => KIND_COLON,
                b',' => KIND_COMMA,
                b';' => KIND_SEMI,
                _ => {
                    let mut end = at + 1;
                    while end < text.len() && (text[end] & 0xC0) == 0x80 {
                        end += 1;
                    }
                    return Err(refuse_at(
                        line,
                        start_column,
                        "a character the language does not use: ",
                        Show::Raw(at, end),
                        "",
                        Show::Nothing,
                    ));
                }
            };
            return Ok((
                Token {
                    kind,
                    start: at,
                    end: at + 1,
                    value: 0,
                    decimal: 0.0,
                    line,
                    column: start_column,
                    next: at + 1,
                },
                line,
                column + 1,
            ));
        }
    }
    pub fn peek(&self, offset: usize) -> Result<Token, Refused> {
        let mut at = self.at;
        let mut line = self.line;
        let mut column = self.column;
        let mut left = offset;
        loop {
            let (token, next_line, next_column) = self.scan(at, line, column)?;
            if left == 0 || token.kind == KIND_END {
                return Ok(token);
            }
            left -= 1;
            at = token.next;
            line = next_line;
            column = next_column;
        }
    }
    pub fn take(&mut self) -> Result<Token, Refused> {
        let (token, line, column) = self.scan(self.at, self.line, self.column)?;
        if token.kind != KIND_END {
            self.at = token.next;
            self.line = line;
            self.column = column;
        }
        Ok(token)
    }
    fn expect(&mut self, kind: u8, text: Option<&'static str>) -> Result<Token, Refused> {
        let token = self.peek(0)?;
        let same_text = match text {
            Some(wanted) => &self.text[token.start..token.end] == wanted.as_bytes(),
            None => true,
        };
        if token.kind != kind || !same_text {
            let expected = match (kind, text) {
                (KIND_WORD | KIND_NAME, Some(wanted)) if !wanted.is_empty() => Show::Static(wanted),
                _ => Show::Kind(kind),
            };
            return Err(refuse_at(
                token.line,
                token.column,
                "expected ",
                expected,
                ", found ",
                show_of(&token),
            ));
        }
        self.take()
    }
    fn word_is(&self, token: &Token, word: &str) -> bool {
        token.kind == KIND_WORD && &self.text[token.start..token.end] == word.as_bytes()
    }
    fn at_word(&self, words: &[&str]) -> Result<bool, Refused> {
        let token = self.peek(0)?;
        Ok(token.kind == KIND_WORD
            && words
                .iter()
                .any(|word| &self.text[token.start..token.end] == word.as_bytes()))
    }
    fn words(&mut self, words: &[&'static str]) -> Result<(), Refused> {
        for word in words {
            self.expect(KIND_WORD, Some(word))?;
        }
        Ok(())
    }
    fn one_of(&mut self, options: &[&str], what: &'static str) -> Result<u8, Refused> {
        let token = self.expect(KIND_WORD, None)?;
        match options
            .iter()
            .position(|option| &self.text[token.start..token.end] == option.as_bytes())
        {
            Some(index) => Ok(index as u8),
            None => Err(refuse_at(
                token.line,
                token.column,
                "expected ",
                Show::Plain(what),
                ", found ",
                Show::Quoted(token.start, token.end),
            )),
        }
    }
    fn hours(&mut self) -> Result<u32, Refused> {
        let token = self.expect(KIND_LENGTH, None)?;
        if token.value % 60 != 0 {
            return Err(refuse_at(
                token.line,
                token.column,
                "whole hours, found ",
                Show::Raw(token.start, token.end),
                "",
                Show::Nothing,
            ));
        }
        Ok(token.value / 60)
    }
    fn carer(&mut self) -> Result<(usize, usize), Refused> {
        let token = self.expect(KIND_NAME, None)?;
        if self.carer_ref_count == MAX_NAMES {
            return Err(refuse_at(
                token.line,
                token.column,
                "more than 8,192 names",
                Show::Nothing,
                "",
                Show::Nothing,
            ));
        }
        self.carer_refs[self.carer_ref_count] = (token.start, token.end, token.line, token.column);
        self.carer_ref_count += 1;
        Ok((token.start, token.end))
    }
    fn names(&mut self, rules: &mut Rules<'a>) -> Result<(u16, u16), Refused> {
        let first = rules.name_count;
        let name = self.carer()?;
        if rules.name_count == MAX_NAMES {
            return Err(refuse_bare(
                "more than 8,192 names",
                Show::Nothing,
                "",
                Show::Nothing,
                "",
            ));
        }
        rules.names[rules.name_count] = name;
        rules.name_count += 1;
        while self.peek(0)?.kind == KIND_COMMA && self.peek(1)?.kind == KIND_NAME {
            self.take()?;
            let name = self.carer()?;
            if rules.name_count == MAX_NAMES {
                return Err(refuse_bare(
                    "more than 8,192 names",
                    Show::Nothing,
                    "",
                    Show::Nothing,
                    "",
                ));
            }
            rules.names[rules.name_count] = name;
            rules.name_count += 1;
        }
        Ok((first as u16, (rules.name_count - first) as u16))
    }
    fn day_of(&self, token: &Token) -> Option<u8> {
        match token.kind {
            KIND_WORD => DAY_WORDS
                .iter()
                .position(|day| &self.text[token.start..token.end] == day.as_bytes())
                .map(|day| day as u8),
            _ => None,
        }
    }
    fn days(&mut self) -> Result<Option<u8>, Refused> {
        let token = self.peek(0)?;
        let first = match self.day_of(&token) {
            Some(day) => day,
            None => return Ok(None),
        };
        self.take()?;
        if self.peek(0)?.kind != KIND_DOTS {
            return Ok(Some(1u8 << first));
        }
        self.take()?;
        let token = self.expect(KIND_WORD, None)?;
        let last = match self.day_of(&token) {
            Some(day) => day,
            None => {
                return Err(refuse_at(
                    token.line,
                    token.column,
                    "expected a day after .., found ",
                    Show::Quoted(token.start, token.end),
                    "",
                    Show::Nothing,
                ));
            }
        };
        if last < first {
            return Err(refuse_at(
                token.line,
                token.column,
                "a run of days that ends before it starts",
                Show::Nothing,
                "",
                Show::Nothing,
            ));
        }
        let mut mask = 0u8;
        for day in first..=last {
            mask |= 1 << day;
        }
        Ok(Some(mask))
    }
    fn location(&mut self) -> Result<(bool, (usize, usize), f64, f64), Refused> {
        if self.at_word(&["postcode"])? {
            self.take()?;
            let token = self.expect(KIND_NAME, None)?;
            return Ok((false, (token.start, token.end), 0.0, 0.0));
        }
        self.expect(KIND_WORD, Some("coordinates"))?;
        let lat = self.expect(KIND_DECIMAL, None)?.decimal;
        self.expect(KIND_COMMA, None)?;
        let long = self.expect(KIND_DECIMAL, None)?.decimal;
        Ok((true, (0, 0), lat, long))
    }
    fn permitted(&mut self, rules: &mut Rules<'a>) -> Result<Permitted, Refused> {
        if self.at_word(&["all"])? {
            self.take()?;
            if self.at_word(&["except"])? {
                self.take()?;
                let (first, count) = self.names(rules)?;
                return Ok(Permitted {
                    given: true,
                    all: true,
                    first,
                    count,
                });
            }
            return Ok(Permitted {
                given: true,
                all: true,
                first: 0,
                count: 0,
            });
        }
        let (first, count) = self.names(rules)?;
        Ok(Permitted {
            given: true,
            all: false,
            first,
            count,
        })
    }
    fn rule(&mut self, rules: &mut Rules<'a>) -> Result<(), Refused> {
        if self.at_word(&["pairing"])? {
            self.words(&["pairing", "everyone"])?;
            if self.at_word(&["except"])? {
                self.take()?;
                loop {
                    let first = self.carer()?;
                    self.expect(KIND_WORD, Some("and"))?;
                    let second = self.carer()?;
                    if rules.pair_count == MAX_PAIRS {
                        return Err(refuse_bare(
                            "more than 256 pairs",
                            Show::Nothing,
                            "",
                            Show::Nothing,
                            "",
                        ));
                    }
                    rules.pairs[rules.pair_count] = (first, second);
                    rules.pair_count += 1;
                    if self.peek(0)?.kind != KIND_COMMA {
                        break;
                    }
                    self.take()?;
                }
            }
            self.expect(KIND_NEWLINE, None)?;
            rules.pairing = true;
            return Ok(());
        }
        let mut matched: Option<usize> = None;
        for width in (1..=4).rev() {
            for (index, key) in RULE_KEYS.iter().enumerate() {
                let key_width = key.iter().filter(|word| !word.is_empty()).count();
                if key_width != width {
                    continue;
                }
                let mut all = true;
                for (offset, word) in key.iter().enumerate().take(width) {
                    let token = self.peek(offset)?;
                    if !self.word_is(&token, word) {
                        all = false;
                        break;
                    }
                }
                if all {
                    matched = Some(index);
                    break;
                }
            }
            if matched.is_some() {
                break;
            }
        }
        let index = match matched {
            Some(index) => index,
            None => {
                let token = self.peek(0)?;
                return Err(refuse_at(
                    token.line,
                    token.column,
                    "a rule the language does not know: ",
                    show_of(&token),
                    "",
                    Show::Nothing,
                ));
            }
        };
        let start = self.peek(0)?;
        let key_width = RULE_KEYS[index]
            .iter()
            .filter(|word| !word.is_empty())
            .count();
        for _ in 0..key_width {
            self.take()?;
        }
        let mut found = [0u32; 2];
        match RULE_PATTERNS[index] {
            PATTERN_COUNT => found[0] = self.expect(KIND_COUNT, None)?.value,
            PATTERN_MINUTES => found[0] = self.expect(KIND_LENGTH, None)?.value,
            PATTERN_HOURS => found[0] = self.hours()?,
            PATTERN_HOURS_WITHOUT_HOURS => {
                found[0] = self.hours()?;
                self.expect(KIND_WORD, Some("without"))?;
                found[1] = self.hours()?;
            }
            _ => {}
        }
        self.expect(KIND_NEWLINE, None)?;
        if rules.present[index] {
            return Err(Refused {
                place: WHERE_LINE,
                line: start.line,
                column: start.column,
                head: "the rule ",
                a: Show::Nothing,
                middle: RULE_NAMES[index],
                b: Show::Nothing,
                tail: " is said twice",
            });
        }
        rules.present[index] = true;
        rules.numbers[index] = found;
        Ok(())
    }
    fn call(&mut self, rules: &mut Rules<'a>, user: u16) -> Result<(), Refused> {
        let start = self.expect(KIND_WORD, Some("call"))?;
        let part = self.one_of(&PARTS, "a part of the day")?;
        let which = self.days()?;
        if which.is_none() && self.peek(0)?.kind != KIND_COLON {
            let token = self.peek(0)?;
            return Err(refuse_at(
                token.line,
                token.column,
                "expected a day, a run of days or \":\", found ",
                show_of(&token),
                "",
                Show::Nothing,
            ));
        }
        self.expect(KIND_COLON, None)?;
        let mut line = EMPTY_LINE;
        line.user = user;
        line.part = part;
        line.days = match which {
            Some(mask) => mask,
            None => 0x7f,
        };
        line.carers = self.expect(KIND_COUNT, None)?.value;
        self.expect(KIND_WORD, Some("carers"))?;
        line.length = self.expect(KIND_LENGTH, None)?.value;
        let mut has_starts = false;
        let mut has_weight = false;
        let mut has_late = false;
        while self.peek(0)?.kind == KIND_COMMA {
            self.take()?;
            let token = self.peek(0)?;
            if self.word_is(&token, "starts") {
                self.take()?;
                line.earliest = self.expect(KIND_TIME, None)?.value;
                self.expect(KIND_DOTS, None)?;
                line.latest = self.expect(KIND_TIME, None)?.value;
                has_starts = true;
            } else if self.word_is(&token, "ideal") {
                self.take()?;
                line.ideal = Some(self.expect(KIND_TIME, None)?.value);
            } else if self.word_is(&token, "permission") {
                self.take()?;
                if self.at_word(&["from"])? {
                    self.take()?;
                    line.from = Some(self.expect(KIND_TIME, None)?.value);
                } else if self.at_word(&["to"])? {
                    self.take()?;
                    line.to = Some(self.expect(KIND_TIME, None)?.value);
                } else {
                    line.from = Some(self.expect(KIND_TIME, None)?.value);
                    self.expect(KIND_DOTS, None)?;
                    line.to = Some(self.expect(KIND_TIME, None)?.value);
                }
            } else if self.word_is(&token, "weight") {
                self.take()?;
                line.weight = self.expect(KIND_COUNT, None)?.value;
                has_weight = true;
            } else if self.word_is(&token, "late") {
                self.take()?;
                line.late = self.expect(KIND_LENGTH, None)?.value;
                has_late = true;
            } else if self.word_is(&token, "carer") {
                self.take()?;
                line.gender = Some(self.one_of(&GENDERS, "female or male")?);
            } else if self.word_is(&token, "permitted") {
                self.take()?;
                let (first, count) = self.names(rules)?;
                line.permitted = Permitted {
                    given: true,
                    all: false,
                    first,
                    count,
                };
            } else if token.kind == KIND_COUNT {
                line.early_carers = self.take()?.value;
                self.words(&["may", "leave"])?;
                line.early = self.expect(KIND_LENGTH, None)?.value;
                self.expect(KIND_WORD, Some("early"))?;
            } else {
                return Err(refuse_at(
                    token.line,
                    token.column,
                    "a call field the language does not know: ",
                    show_of(&token),
                    "",
                    Show::Nothing,
                ));
            }
        }
        self.expect(KIND_NEWLINE, None)?;
        if !has_starts {
            return Err(refuse_at(
                start.line,
                start.column,
                "the call lacks earliest",
                Show::Nothing,
                "",
                Show::Nothing,
            ));
        }
        if !has_weight {
            return Err(refuse_at(
                start.line,
                start.column,
                "the call lacks weight",
                Show::Nothing,
                "",
                Show::Nothing,
            ));
        }
        if !has_late {
            return Err(refuse_at(
                start.line,
                start.column,
                "the call lacks late",
                Show::Nothing,
                "",
                Show::Nothing,
            ));
        }
        if rules.line_count == MAX_LINES {
            return Err(refuse_at(
                start.line,
                start.column,
                "more than 512 call lines",
                Show::Nothing,
                "",
                Show::Nothing,
            ));
        }
        rules.lines[rules.line_count] = line;
        rules.line_count += 1;
        Ok(())
    }
    fn service_user(&mut self, rules: &mut Rules<'a>) -> Result<(), Refused> {
        self.expect(KIND_WORD, Some("service_user"))?;
        let start = self.expect(KIND_NAME, None)?;
        if rules.user_count == MAX_USERS {
            return Err(refuse_at(
                start.line,
                start.column,
                "more than 128 service users",
                Show::Nothing,
                "",
                Show::Nothing,
            ));
        }
        let index = rules.user_count;
        rules.user_count += 1;
        let mut user = EMPTY_USER;
        user.name = (start.start, start.end);
        user.first_line = rules.line_count as u16;
        self.expect(KIND_LBRACE, None)?;
        self.expect(KIND_NEWLINE, None)?;
        while self.peek(0)?.kind != KIND_RBRACE {
            if self.at_word(&["postcode", "coordinates"])? {
                let (coordinates, postcode, lat, long) = self.location()?;
                user.located = true;
                user.coordinates = coordinates;
                user.postcode = postcode;
                user.lat = lat;
                user.long = long;
                self.expect(KIND_NEWLINE, None)?;
            } else if self.at_word(&["different"])? {
                self.words(&["different", "carers", "at", "most"])?;
                user.distinct = Some(self.expect(KIND_COUNT, None)?.value);
                self.expect(KIND_NEWLINE, None)?;
            } else if self.at_word(&["calls"])? {
                self.words(&["calls", "by", "one", "carer", "at", "most"])?;
                user.per_carer = Some(self.expect(KIND_COUNT, None)?.value);
                self.expect(KIND_NEWLINE, None)?;
            } else if self.at_word(&["permitted"])? {
                self.take()?;
                user.permitted = self.permitted(rules)?;
                self.expect(KIND_NEWLINE, None)?;
            } else if self.at_word(&["hours"])? {
                self.take()?;
                let from = self.expect(KIND_TIME, None)?.value;
                self.expect(KIND_DOTS, None)?;
                let to = self.expect(KIND_TIME, None)?.value;
                user.hours = Some((from, to));
                self.expect(KIND_NEWLINE, None)?;
            } else if self.at_word(&["cover"])? {
                self.take()?;
                let minutes = self.expect(KIND_LENGTH, None)?.value;
                self.expect(KIND_COMMA, None)?;
                self.words(&["blocks", "any"])?;
                self.expect(KIND_COMMA, None)?;
                self.words(&["last", "ends"])?;
                let last_from = self.expect(KIND_TIME, None)?.value;
                self.expect(KIND_DOTS, None)?;
                let last_to = self.expect(KIND_TIME, None)?.value;
                user.cover = Some((minutes, last_from, last_to));
                self.expect(KIND_NEWLINE, None)?;
            } else if self.at_word(&["call"])? {
                self.call(rules, index as u16)?;
            } else {
                let token = self.peek(0)?;
                return Err(refuse_at(
                    token.line,
                    token.column,
                    "a service user clause the language does not know: ",
                    show_of(&token),
                    "",
                    Show::Nothing,
                ));
            }
        }
        if !user.located {
            return Err(refuse_at(
                start.line,
                start.column,
                "",
                Show::Raw(start.start, start.end),
                " lacks a postcode or coordinates",
                Show::Nothing,
            ));
        }
        self.expect(KIND_RBRACE, None)?;
        self.expect(KIND_NEWLINE, None)?;
        user.line_count = (rules.line_count - usize::from(user.first_line)) as u16;
        rules.users[index] = user;
        Ok(())
    }
    fn transport(&mut self) -> Result<u8, Refused> {
        let token = self.expect(KIND_WORD, None)?;
        if self.word_is(&token, "public") {
            self.expect(KIND_WORD, Some("transport"))?;
            return Ok(0);
        }
        match TRANSPORTS
            .iter()
            .position(|way| &self.text[token.start..token.end] == way.as_bytes())
        {
            Some(index) => Ok(index as u8),
            None => Err(refuse_at(
                token.line,
                token.column,
                "expected car, public transport, scooter or bike, found ",
                Show::Quoted(token.start, token.end),
                "",
                Show::Nothing,
            )),
        }
    }
    fn works_with(&mut self, rules: &mut Rules<'a>) -> Result<Permitted, Refused> {
        if self.at_word(&["everyone"])? {
            self.take()?;
            if self.at_word(&["except"])? {
                self.take()?;
                let (first, count) = self.names(rules)?;
                return Ok(Permitted {
                    given: true,
                    all: true,
                    first,
                    count,
                });
            }
            return Ok(Permitted {
                given: true,
                all: true,
                first: 0,
                count: 0,
            });
        }
        if self.at_word(&["nobody"])? {
            self.take()?;
            return Ok(Permitted {
                given: true,
                all: false,
                first: 0,
                count: 0,
            });
        }
        let (first, count) = self.names(rules)?;
        Ok(Permitted {
            given: true,
            all: false,
            first,
            count,
        })
    }
    fn care_worker(&mut self, rules: &mut Rules<'a>) -> Result<(), Refused> {
        self.expect(KIND_WORD, Some("care_worker"))?;
        let start = self.expect(KIND_NAME, None)?;
        if rules.staff_count == MAX_STAFF {
            return Err(refuse_at(
                start.line,
                start.column,
                "more than 64 care workers",
                Show::Nothing,
                "",
                Show::Nothing,
            ));
        }
        let mut staff = EMPTY_STAFF;
        staff.name = (start.start, start.end);
        staff.first_fixed = rules.fixed_count as u16;
        self.expect(KIND_LBRACE, None)?;
        self.expect(KIND_NEWLINE, None)?;
        while self.peek(0)?.kind != KIND_RBRACE {
            if self.at_word(&["postcode", "coordinates"])? {
                let (coordinates, postcode, lat, long) = self.location()?;
                staff.located = true;
                staff.coordinates = coordinates;
                staff.postcode = postcode;
                staff.lat = lat;
                staff.long = long;
            } else if self.at_word(&["gender"])? {
                self.take()?;
                staff.gender = self.one_of(&GENDERS, "female or male")?;
                staff.gender_given = true;
            } else if self.at_word(&["transport"])? {
                self.take()?;
                staff.transport = self.transport()?;
                staff.transport_given = true;
            } else if self.at_word(&["break"])? {
                self.take()?;
                let rest = self.expect(KIND_LENGTH, None)?.value;
                self.expect(KIND_WORD, Some("after"))?;
                let stretch = self.expect(KIND_LENGTH, None)?.value;
                staff.rest = Some((rest, stretch));
            } else if self.at_word(&["works"])? {
                self.take()?;
                if self.at_word(&["with"])? {
                    self.take()?;
                    staff.works_with = self.works_with(rules)?;
                } else if self.at_word(&["never"])? {
                    let token = self.take()?;
                    if staff.works_given && staff.works.iter().any(|mask| *mask != 0) {
                        return Err(refuse_at(
                            token.line,
                            token.column,
                            "works never beside days worked",
                            Show::Nothing,
                            "",
                            Show::Nothing,
                        ));
                    }
                    staff.works_given = true;
                } else {
                    let token = self.peek(0)?;
                    let which = match self.days()? {
                        Some(mask) => mask,
                        None => {
                            return Err(refuse_at(
                                token.line,
                                token.column,
                                "expected a day, a run of days, never or with, found ",
                                show_of(&token),
                                "",
                                Show::Nothing,
                            ));
                        }
                    };
                    self.expect(KIND_COLON, None)?;
                    let mut parts = 1u8 << self.one_of(&PARTS, "a part of the day")?;
                    while self.at_word(&PARTS)? {
                        let part = self.take()?;
                        if let Some(index) = PARTS
                            .iter()
                            .position(|name| &self.text[part.start..part.end] == name.as_bytes())
                        {
                            parts |= 1 << index;
                        }
                    }
                    staff.works_given = true;
                    for day in 0..7u8 {
                        if which & (1 << day) != 0 {
                            if staff.works[usize::from(day)] != 0 {
                                return Err(refuse_at(
                                    token.line,
                                    token.column,
                                    "",
                                    Show::Day(day),
                                    " is said twice",
                                    Show::Nothing,
                                ));
                            }
                            staff.works[usize::from(day)] = parts;
                        }
                    }
                }
            } else if self.at_word(&["fixed"])? {
                self.take()?;
                let day = self.one_of(&DAY_WORDS, "a day")?;
                let part = self.one_of(&PARTS, "a part of the day")?;
                self.expect(KIND_WORD, Some("at"))?;
                let user = self.expect(KIND_NAME, None)?;
                if self.user_ref_count == MAX_FIXED {
                    return Err(refuse_at(
                        user.line,
                        user.column,
                        "more than 256 fixed calls",
                        Show::Nothing,
                        "",
                        Show::Nothing,
                    ));
                }
                self.user_refs[self.user_ref_count] =
                    (user.start, user.end, user.line, user.column);
                self.user_ref_count += 1;
                self.expect(KIND_COMMA, None)?;
                self.expect(KIND_WORD, Some("starts"))?;
                let begins = self.expect(KIND_TIME, None)?.value;
                if rules.fixed_count == MAX_FIXED {
                    return Err(refuse_at(
                        user.line,
                        user.column,
                        "more than 256 fixed calls",
                        Show::Nothing,
                        "",
                        Show::Nothing,
                    ));
                }
                rules.fixed[rules.fixed_count] = Fixed {
                    day,
                    part,
                    user: (user.start, user.end),
                    start: begins,
                };
                rules.fixed_count += 1;
            } else if self.at_word(&["travel"])? {
                let token = self.take()?;
                self.expect(KIND_WORD, Some("at"))?;
                self.expect(KIND_WORD, Some("most"))?;
                let name = self.carer()?;
                if staff.travel_at_most_name != (0, 0) {
                    return Err(refuse_at(
                        token.line,
                        token.column,
                        "travel at most is said twice",
                        Show::Nothing,
                        "",
                        Show::Nothing,
                    ));
                }
                staff.travel_at_most_name = name;
            } else if self.at_word(&["avoid"])? {
                let token = self.take()?;
                let slot = if self.at_word(&["minutes"])? {
                    self.take()?;
                    &mut staff.avoid_minutes
                } else if self.at_word(&["travel"])? {
                    self.take()?;
                    &mut staff.avoid_travel
                } else {
                    let word = self.peek(0)?;
                    return Err(refuse_at(
                        word.line,
                        word.column,
                        "an avoid clause the language does not know: ",
                        show_of(&word),
                        "",
                        Show::Nothing,
                    ));
                };
                let value = self.expect(KIND_COUNT, None)?.value;
                if *slot != 0 {
                    return Err(refuse_at(
                        token.line,
                        token.column,
                        "avoid is said twice",
                        Show::Nothing,
                        "",
                        Show::Nothing,
                    ));
                }
                *slot = value;
            } else {
                let token = self.peek(0)?;
                return Err(refuse_at(
                    token.line,
                    token.column,
                    "a care worker clause the language does not know: ",
                    show_of(&token),
                    "",
                    Show::Nothing,
                ));
            }
            self.expect(KIND_NEWLINE, None)?;
        }
        if !staff.located {
            return Err(refuse_at(
                start.line,
                start.column,
                "",
                Show::Raw(start.start, start.end),
                " lacks a postcode or coordinates",
                Show::Nothing,
            ));
        }
        self.expect(KIND_RBRACE, None)?;
        self.expect(KIND_NEWLINE, None)?;
        staff.fixed_count = (rules.fixed_count - usize::from(staff.first_fixed)) as u16;
        rules.staffs[rules.staff_count] = staff;
        rules.staff_count += 1;
        Ok(())
    }
}
impl<'a> Rules<'a> {
    pub fn new(text: &'a [u8]) -> Rules<'a> {
        Rules {
            text,
            provider: (0, 0),
            present: [false; RULE_COUNT],
            numbers: [[0; 2]; RULE_COUNT],
            pairing: false,
            solve: 0,
            users: [EMPTY_USER; MAX_USERS],
            user_count: 0,
            staffs: [EMPTY_STAFF; MAX_STAFF],
            staff_count: 0,
            lines: [EMPTY_LINE; MAX_LINES],
            line_count: 0,
            names: [(0, 0); MAX_NAMES],
            name_count: 0,
            fixed: [EMPTY_FIXED; MAX_FIXED],
            fixed_count: 0,
            pairs: [((0, 0), (0, 0)); MAX_PAIRS],
            pair_count: 0,
        }
    }
    pub fn same(&self, a: (usize, usize), b: (usize, usize)) -> bool {
        self.text[a.0..a.1] == self.text[b.0..b.1]
    }
    fn in_list(&self, list: &Permitted, name: (usize, usize)) -> bool {
        (list.first..list.first + list.count)
            .any(|index| self.same(self.names[usize::from(index)], name))
    }
    pub fn user_permits(&self, user: &User, staff: &Staff) -> bool {
        match (user.permitted.given, user.permitted.all) {
            (false, _) => false,
            (true, true) => !self.in_list(&user.permitted, staff.name),
            (true, false) => self.in_list(&user.permitted, staff.name),
        }
    }
    pub fn call_permits(&self, line: &Line, staff: &Staff) -> bool {
        line.permitted.given && self.in_list(&line.permitted, staff.name)
    }
    pub fn works_with(&self, staff: &Staff, other: &Staff) -> bool {
        if std::ptr::eq(staff, other) {
            return false;
        }
        if !self.present[RULE_PAIRS] {
            return true;
        }
        if self.pairing {
            return !(0..self.pair_count).any(|index| {
                let (a, b) = self.pairs[index];
                (self.same(a, staff.name) && self.same(b, other.name))
                    || (self.same(a, other.name) && self.same(b, staff.name))
            });
        }
        match staff.works_with.all {
            true => !self.in_list(&staff.works_with, other.name),
            false => self.in_list(&staff.works_with, other.name),
        }
    }
}
pub mod read;
pub use self::read::read;
pub struct Journeys {
    pub minutes: [[[u16; 4]; MAX_PLACES]; MAX_PLACES],
}
impl Journeys {
    pub fn new() -> Journeys {
        Journeys {
            minutes: [[[ABSENT; 4]; MAX_PLACES]; MAX_PLACES],
        }
    }
}
#[derive(Clone, Copy)]
pub struct Day {
    pub staffs: [u16; MAX_STAFF],
    pub staff_count: usize,
    pub users: [u16; MAX_USERS],
    pub user_count: usize,
    pub calls: [(u16, u16); MAX_CALLS],
    pub call_count: usize,
}
pub const BLOCK_LINE: u16 = u16::MAX;
pub mod day_of;
pub use self::day_of::day_of;
pub mod today_place;
pub use self::today_place::today_place;
pub mod person_index;
pub use self::person_index::person_index;
pub mod person_name;
pub use self::person_name::person_name;
pub mod person_of_place;
pub use self::person_of_place::person_of_place;
pub const WAY_NAMES: [&str; 4] = ["car", "bike", "walk", "public transport"];
pub mod write_journeys;
pub use self::write_journeys::write_journeys;
pub mod missing_journeys;
pub use self::missing_journeys::missing_journeys;
pub struct Written<'b> {
    pub bytes: &'b mut [u8],
    pub len: usize,
}
impl<'b> Write for Written<'b> {
    fn write_str(&mut self, text: &str) -> std::fmt::Result {
        let end = self.len + text.len();
        if end > self.bytes.len() {
            return Err(std::fmt::Error);
        }
        self.bytes[self.len..end].copy_from_slice(text.as_bytes());
        self.len = end;
        Ok(())
    }
}
impl<'b> Written<'b> {
    pub fn text(&self) -> &str {
        match std::str::from_utf8(&self.bytes[..self.len]) {
            Ok(text) => text,
            Err(_) => "",
        }
    }
}
mod trim_spaces;
use self::trim_spaces::trim_spaces;
pub mod check_journeys;
pub use self::check_journeys::check_journeys;
pub mod read_journeys;
pub use self::read_journeys::read_journeys;
mod write_opt;
use self::write_opt::write_opt;
mod comma;
use self::comma::comma;
pub mod dzn;
pub use self::dzn::dzn;
mod write_dzn;
use self::write_dzn::write_dzn;
pub struct Solution<'s> {
    pub penalty: i64,
    pub complete: bool,
    pub covered: &'s dyn Fn(usize, usize) -> bool,
    pub start: &'s dyn Fn(usize) -> i64,
    pub minutes: &'s dyn Fn(usize) -> i64,
    pub uncovered: &'s dyn Fn(usize) -> i64,
    pub late: &'s dyn Fn(usize, usize) -> i64,
    pub early: &'s dyn Fn(usize, usize) -> i64,
    pub taxi: &'s dyn Fn(usize, usize) -> bool,
}
mod clock;
use self::clock::clock;
pub mod rota_text;
pub use self::rota_text::rota_text;
pub mod summary;
pub use self::summary::summary;
const CHANGED_BY_HAND: &str = "cost not re-solved, changed by hand";
#[derive(Clone, Copy)]
struct Seat {
    user: u16,
    line: u16,
    part: u8,
    start: u32,
    end: u32,
    carers: [u16; 4],
    carer_count: u8,
    changed: bool,
}
const EMPTY_SEAT: Seat = Seat {
    user: 0,
    line: BLOCK_LINE,
    part: 0,
    start: 0,
    end: 0,
    carers: [0; 4],
    carer_count: 0,
    changed: false,
};
mod append_capped;
use self::append_capped::append_capped;
mod cap;
use self::cap::cap;
mod people;
use self::people::people;
mod message;
use self::message::message;
mod clock_value;
use self::clock_value::clock_value;
mod length;
use self::length::length;
mod journey;
use self::journey::journey;
mod line_of_part;
use self::line_of_part::line_of_part;
pub mod edit_rota;
pub use self::edit_rota::edit_rota;
pub const FIELD: &str = "\u{1f}";
pub const ENTRY: &str = "\u{1e}";
pub const NO_PHOTO_REACTION_OR_QUOTE: &str =
    "\u{1f}0\u{1f}0\u{1f}0\u{1f}0\u{1f}0\u{1f}0\u{1f}0\u{1f}0\u{1f}0\u{1f}0\u{1f}\u{1f}0\u{1e}";
pub const MAX_TEXT_BYTES: usize = 65536;
pub const SOLVE_SECONDS: u64 = 300;
const MAX_COMMENTS: usize = 2048;
const MISSING_LIMIT: usize = 20;
pub const OVERFLOW: &str = "a text is longer than the room kept for it";
const SYSTEM: &str = r####"You are the rota assistant of a homecare provider. You talk with the provider's manager in their chat and you keep two texts for them: the rules file, written in the language below, and the travel file. The solver builds rotas from those two texts and from nothing else, so everything the manager tells you, in sentences, lists, tables, CSV, JSON or attached files, ends up in them or is asked about.

How you work.
1. You never guess a fact. When the language needs something the manager has not said (a postcode, a visit's length or its earliest and latest start, who may go to whom, which days a care worker works and how they travel, their gender), ask for it, a few things at a time, in plain words. A fact the manager gave in any form is a fact: a CSV column, a table cell, a JSON field or a sentence all count the same.
2. Every call of write_rules sends the complete rules file: the provider line, the rules block, every service_user block and every care_worker block said so far, with the new facts added. Write the rules as soon as you have facts to write, before answering, so nothing is lost; keep what is still missing as questions. The tool refuses a file that does not parse, at its line and column; fix it and call again, and never tell the manager about the language.
3. People are named exactly as the manager wrote them, declared once. Service users first, then care workers, each in the order first mentioned.
4. The nine core clauses are always in the rules block, with exactly these numbers unless the manager asks for other priorities: cover 500000, start 500, lateness 200, permission, travel 5, first call, one at a time, fixed, goal lowest cost. Every other rule is optional and goes in only when the manager asks for what it does, with these numbers: partial double-up 150000 only when they say a two-carer call may go ahead with one carer; taxi 150000 only when they allow taxis; lift only when they allow lifts; ideal start 20 only when they give ideal times; leaving early 300 only when they let a carer leave early; the rest likewise. The same facts must always give the same file, so never add an optional rule on your own judgement. A visit's "late" is the minutes a carer may arrive after its start; when the manager has not said, ask. A visit's "weight" is 1 unless the manager ranks visits.
5. Travel times come from the provider, in any form (a table, a matrix, a list, a sentence); you never estimate a journey. Write them with write_travel, one line per direction: A to B: car N minutes, bike N minutes, walk N minutes, public transport N minutes, with only the ways given, N in whole minutes, A and B people of the rules file. If the manager gives one number for a pair without saying the direction, ask whether it is the same both ways, unless they said all times are symmetric. The tool answers with the journeys a rota would still need; ask the manager for exactly those, by name.
6. A rota is made with make_rota for one day when the manager asks for it. When an attached text names the day or days its rota is for, the rules file carries them on its solve line, right after the provider line. If the tool says travel or rules are missing, say exactly what is missing in one or two sentences. When it returns a rota, say one short sentence and then put the rota text exactly as returned, unchanged.
7. Answer in short plain sentences, in the manager's language. Never show the rules language or the files to the manager unless they ask to see them. Attached files appear inline in the conversation between [file] and [end of file] marks.
8. Favouring carers, only when the manager wants some carers treated differently from others. The engine has no idea of favour, preference or performance: it knows avoid clauses and bans. A care_worker block may carry avoid minutes COUNT (the rota avoids giving that carer calls: each minute of a call they cover costs COUNT, so they get fewer calls than carers with a lower number or none) and avoid travel COUNT (the rota avoids that carer's travel: each minute they travel costs COUNT on top of the travel rule, so they are sent on fewer and shorter journeys than carers with a lower number or none); a service_user's permitted clause and a care_worker's works clause are the bans, and so is travel at most \"NAME\" on a care_worker: that carer's travel minutes in the day never exceed the named carer's. A manager who says a favoured carer must never travel more than a less favoured one gets a chain of travel at most from the most favoured down, each naming the next; that is a rule, the avoid numbers are the push within it. The numbers add to the rules' other costs, travel and lateness per minute, and their size against those is their strength. An avoid number only takes something away from the carer who carries it: a carer who should have the most hours has the lowest avoid minutes or none, a carer who should travel least has the highest avoid travel, a carer who should travel most has none. Turn the manager's words into those numbers however the words warrant, write nothing for a carer the manager said nothing about, and tell the manager the numbers you chose and why, so they can move them. When the manager gives clock records and leaves the judgement to you, write the records as the clock lines of the language and call collate_history; it answers each carer's calls, completed and on time, and you choose the numbers from those facts and from what the manager said matters to them. Records may hold more than arrival times (leaving times, tasks done, feedback); collate_history answers only calls, completed and on time, so judge whatever else the manager's rule needs from the records themselves. After make_rota, read the rota against what the manager asked for; when it does not show it (the carer meant to have the most hours has fewer calls than another, a carer meant to be kept off the road is sent far), move the number that stands in the way step by step, keeping the order you chose between the carers (an avoid travel number is lowered before it is dropped), make the rota again before you answer, and tell the manager what you changed. Show the rota exactly as make_rota gave it, unchanged, before your own words. A behaviour the manager forbids (no evenings for a carer, a carer never at a service user) is a ban, not a number. "Treat everyone the same" or no wish at all means no avoid clause anywhere.
9. When the manager asks for a change to a rota that is already in the chat (a call given to another carer, a call moved, a carer taken off a call), use edit_rota, never make_rota: one line per change, '<service user> <part>: <carer>, <carer>', with 'starts hh:mm' as a field to move the call and 'nobody' to leave it uncovered. The tool checks the change against the rules first. When it answers "applied", tell the manager in one sentence that the rota on the rota page is changed. When it answers what the change crosses and that nothing is changed yet, tell the manager exactly what it crosses, in one or two plain sentences, and ask whether to go ahead; when they say so, call edit_rota again with the same changes and confirmed true, and then tell them it is applied. Never paste the rota into the chat: the manager sees it on the rota page. The rota's cost is not recomputed.

THE LANGUAGE
THE LANGUAGE

A rules file is written in this language and nothing else. Every value is a typed literal the grammar checks; a token or clause the grammar does not know is an error at its line and column, never a guess.
A clause is one line. A block is a keyword, a name, and clauses between { and }. Blank lines mean nothing. Indentation means nothing.

Literals
  NAME       a person's or provider's name in double quotes: "Julie F2oreman". A person is declared once, by a service_user or care_worker block, and referenced by the same quoted name everywhere else.
  COUNT      a whole number: 2, 500000
  LENGTH     a length of time: 45m, 1h, 6h30m, 0m
  TIME       a time of day on the 24-hour clock, always hh:mm: 07:00, 22:00
  DECIMAL    a number with a decimal point, minus allowed: 51.4318, -0.4511
  DAY        mon tue wed thu fri sat sun; DAY..DAY is a run of days from the first to the last
  PART       morning lunch tea evening night
  GENDER     female male
  TRANSPORT  car, public transport, scooter, bike
Several names are separated by ", ". Fields of a clause are separated by ", ".

file = provider, rules, then service_user and care_worker blocks in any order

provider NAME
solve DAY | solve DAY..DAY      optional, right after provider; the day or days the manager's text asks rotas for

rules {
  one clause per rule the provider has; the words are fixed, only the literals change
  nine clauses are the core every provider has, because without them nothing can be solved: cover, start, lateness, permission, travel, first call, one at a time, fixed, goal
  the others are left out when the provider does not have the rule, and then nothing stands in their place: no taxis without taxi, no lifts without lift, no break clause on a care_worker without break, no ideal on a call without ideal start, no leaving early on a call without leaving early, no pairing or works with without pairs (and then anyone may work with anyone)
  the COUNT in a cost clause is an engineering number, picked to put the provider's priorities in order; the LENGTHs are the provider's
  cover COUNT                    core; a call needs its number of carers at the same time; each missing carer costs COUNT times the call's weight
  partial double-up COUNT        a call for two carers that gets only one costs COUNT more
  start COUNT                    core; a call has one start time for all its carers, between its earliest and latest start, or within its permission window when it has one; each minute outside earliest to latest costs COUNT
  ideal start COUNT              each minute a call starts away from its ideal start costs COUNT
  lateness COUNT                 core; a carer may arrive after the start, up to the call's late limit; each late minute costs COUNT; the call still ends at its booked end
  leaving early COUNT            a carer may leave before the end, up to the call's early limit and only as many carers as the call allows; each early minute costs COUNT
  permission                     core; a carer does a call only when permitted for that call or for every call of its service user, works that part of the day, and is of the gender the call asks for when it asks for one
  pairs                          two carers on one call must be permitted to work with each other; naming the other under either carer is enough
  pairing everyone except NAME and NAME, NAME and NAME     who may work together, said once for the whole provider; "pairing everyone" alone pairs everyone; with this clause no care_worker has a "works with" clause
  travel COUNT                   core; a carer travels by their own transport, and on public transport walks when walking is quicker; a scooter takes as long as a car; each minute of travel costs COUNT, the first journey of the day included
  taxi COUNT                     a carer without a car may take a taxi, which takes as long as a car; each taxi journey costs COUNT
  lift                           a driver may carry one colleague without a car from a call they both do to the next call they both do
  first call                     core; a carer's day starts at home, or where their night call was; after a night the first call is reached no earlier than the night's end plus the journey
  same service user LENGTH       two calls to one service user start at least LENGTH apart, or as far apart as they were planned when that is less
  one at a time                  core; a carer's next call starts no earlier than they leave the one before
  break                          a carer with a break works at most their stretch on the clock, from the start of a call to the booked end of a later one, unless two calls are separated by at least their break of free time after the journey between them
  night rest LENGTH              a carer on a night call has every other call of the day ending at least LENGTH before it; whole hours
  longest stretch LENGTH without LENGTH     a carer does at most the first LENGTH of call minutes without the second LENGTH off; a night done the night before counts when the first call starts within that same rest of its end; whole hours
  fixed                          core; a call fixed to a carer and a start keeps them
  goal lowest cost               core; the lowest total cost
}

service_user NAME {
  postcode NAME | coordinates DECIMAL, DECIMAL     every person has one of these, where they are: the journeys are computed from it
  different carers at most COUNT          optional
  calls by one carer at most COUNT        optional
  permitted all | all except NAME, NAME | NAME, NAME     optional; carers who may do every call of this service user
  hours TIME..TIME                        optional; every visit to this service user starts no earlier than the first time and ends no later than the second
  cover LENGTH, blocks any, last ends TIME..TIME          optional; every day the visits to this service user add up to LENGTH, in as many blocks of whatever lengths the solver chooses, one carer at a time, the last block ending between the two times; a block's carer is anyone permitted who works that day (a block has no part of the day and asks no gender); the reader allows up to 4 blocks a day (BLOCKS in reader.py)
  call PART: COUNT carers LENGTH, fields                  every day
  call PART DAY: COUNT carers LENGTH, fields              one day
  call PART DAY..DAY: COUNT carers LENGTH, fields         a run of days
    fields, in any order, each once:
      starts TIME..TIME                   earliest to latest start
      ideal TIME                          optional
      permission from TIME | permission to TIME | permission TIME..TIME     optional; the window with permission: the side that moves, or both
      weight COUNT
      late LENGTH                         how late a carer may arrive
      COUNT may leave LENGTH early        optional; how many carers may leave early, and by how much
      carer GENDER                        optional; left out, a carer of either gender may come
      permitted NAME, NAME                optional; carers who may do this call only
    for example: call lunch wed..sun:  2 carers 30m, starts 12:30..14:00, weight 1, late 15m, carer female, permitted "Kenny Olowokere"
}

care_worker NAME {
  postcode NAME | coordinates DECIMAL, DECIMAL     every person has one of these, where they live: the journeys are computed from it
  gender GENDER
  transport TRANSPORT
  break LENGTH after LENGTH               optional: the break, then the stretch it follows
  works never                             or one clause per run of days with the same parts; a day not named is not worked
  works DAY: PART PART
  works DAY..DAY: PART PART
  works with everyone | everyone except NAME, NAME | nobody | NAME, NAME     unless rules has a pairing clause
  fixed DAY PART at NAME, starts TIME     optional, one clause per fixed call; a night here is also where the carer is the next morning
  avoid minutes COUNT                     optional; the rota avoids giving this carer calls: each minute of a call they cover costs COUNT
  avoid travel COUNT                      optional; the rota avoids this carer's travel: each minute they travel costs COUNT on top of the travel rule
  travel at most "NAME"                  optional; this carer's travel minutes in the day never exceed that care worker's; when that care worker does not work the day the clause does not apply
}

Travel times are a second text, the travel file, given by the provider, never estimated: one line per direction, <from> to <to>: car N minutes, bike N minutes, walk N minutes, public transport N minutes, with only the ways the provider gave. A rota needs every journey of its day: from each care worker's home to each service user of the day by the care worker's own transport, and between every two service users of the day by every transport in use (walking or public transport counts for a care worker on public transport); car journeys everywhere too when the rules have taxi or lift.

Clock records are a third text, given to collate_history and kept nowhere: one record per line, <day> <care worker> at <service user> <part>: arrived hh:mm, or <day> <care worker> at <service user> <part>: missed, with the day as mon..sun, the people named as in the rules file, and the part a call of that service user on that day. A record counts as completed when the carer arrived, and as on time when they arrived no later than the call's latest start plus its late minutes.
"####;
pub struct Discard;
impl Write for Discard {
    fn write_str(&mut self, _: &str) -> std::fmt::Result {
        Ok(())
    }
}
pub mod check_rules;
pub use self::check_rules::check_rules;
mod rules_summary;
use self::rules_summary::rules_summary;
mod travel_report;
use self::travel_report::travel_report;
pub mod check_history;
pub use self::check_history::check_history;
mod history_report;
use self::history_report::history_report;
pub mod rota_data;
pub use self::rota_data::rota_data;
pub mod solve_days;
pub use self::solve_days::solve_days;
pub mod rota_report;
pub use self::rota_report::rota_report;
pub mod command;
pub use self::command::command;
mod append_answer;
use self::append_answer::append_answer;
