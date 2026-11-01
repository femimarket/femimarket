use crate::asset::list_file::AssetListFile;
use crate::asset::list_file::KIND_ASSET_LIST_FILE;
use crate::care::list_shift::CareListShift;
use crate::care::list_shift::KIND_CARE_LIST_SHIFT;
use crate::care::list_slot::CareListSlot;
use crate::care::list_slot::KIND_CARE_LIST_SLOT;
use crate::chat::list_post::ChatListPost;
use crate::chat::list_post::KIND_CHAT_LIST_POST;
use crate::chat::list_reply::ChatListReply;
use crate::chat::list_reply::KIND_CHAT_LIST_REPLY;
use crate::db_service::DbService;
use crate::geo::list_geo::GeoListGeo;
use crate::geo::list_geo::KIND_GEO_LIST_GEO;
use crate::graph::list_link::GraphListLink;
use crate::graph::list_link::KIND_GRAPH_LIST_LINK;
use crate::id_service::IdService;
use crate::user::list_id::KIND_USER_LIST_ID;
use crate::user::list_id::UserListId;
use std::fmt::Write;
const FIELD: &str = "\u{1f}";
const ENTRY: &str = "\u{1e}";
const MAX_TEXT_BYTES: usize = 65536;
const EARTH_RADIUS_METRES: f64 = 6_371_000.0;
const DAYS: [&str; 7] = [
    "Monday",
    "Tuesday",
    "Wednesday",
    "Thursday",
    "Friday",
    "Saturday",
    "Sunday",
];
const PARTS: [&str; 5] = ["morning", "lunch", "tea", "evening", "night"];
const WRITE_FAILED: &str = "the visit could not be written as text";
const TRIGGER: &str = "Clock in";
const CODE_START: &str = "To clock in, write ";
const CODE_END: &str = " on a piece of paper, hold it in front of the service user's front door and send a photo of both.";
const SYSTEM: &str = "You record a care worker's arrival at a service user's home for one visit. You are given the visit, the time now, how many minutes after the visit's start time it is, the code the worker must show, any photo the worker sent, the worker's earlier clock-ins at this service user, and the conversation so far. Apply these rules the same way every time. 1. The visit must be on today's day of the week; if it is not, refuse, and nothing is recorded. 2. If an earlier clock-in shows this worker already arrived for this visit today, refuse a second one. 3. The worker must be shown to be at the home by a photo sent with their latest message: a piece of paper with the code written on it, held in front of the front door of a home; a house number does not have to show. The paper must show exactly the code you are given, every digit, in the same order. The worker's word alone is never enough, and no position is used. When the latest message has no such photo, ask for it and nothing else; when a photo does not show the code on paper in front of a front door, say what is missing and ask for a new photo; when the worker answers twice without sending one, refuse and tell them to call the office, who will add the clock-in by hand. 4. When it is more than 15 minutes after the visit's start time, the worker must give the reason they are late: ask for it unless they already gave one, and do not clock them in until they give one; put their reason in late_reason. Early, or up to 15 minutes late, needs no question and late_reason is empty. Once a needed reason is given, being late is never a reason to refuse. When rules 1 to 3 are met and any reason needed under rule 4 has been given, call clock_in at once, with one line of notes about the service user and one line saying why you accepted. Nothing is recorded until you call clock_in. Answer in one or two short plain sentences. Name people by their names, never by ids.";
pub mod command;
pub use self::command::command;
