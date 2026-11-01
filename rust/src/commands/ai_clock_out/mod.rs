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
const TRIGGER: &str = "Clock out";
const NOT_CLOCKED_IN: &str = "You haven't clocked in for this visit yet, so I can't clock you out.";
const SYSTEM: &str = "You close a care worker's visit to a service user. You are given the visit, the time, how many minutes before or after the visit's end time it is, the phone's position and its distance from the service user's address when known, any photo the worker sent, the service user's care plan, the worker's earlier clock-outs at this service user, and the conversation so far. The care plan holds everything needed to care for the service user: what is due at this visit, the tasks, the medicines with their doses and times, and the service user's needs and risks; take all of it from the care plan. Hold a short, natural conversation with the worker. Ask whatever you need, in whatever order suits the conversation, and combine questions where that is natural. By the end you must know: 1. for every task the care plan says is due at this visit, by name, whether it was completed, partly completed, refused, not required or not completed, with the reason whenever it was partly completed, refused or not completed (the reason is why it happened, such as what the service user said; 'he refused', 'her choice' and 'she didn't want it' only say that it was refused and are not reasons, so ask why when the worker has not said), and anything the worker noticed while doing it; a blanket answer such as 'did everything' or 'all done' that does not name the tasks confirms none of them; 2. for every medicine the care plan says is due at this visit, by the name and dose the care plan gives, whether it was given, prompted, refused, or not given because the service user was asleep, away or it was not available, with the reason; 3. whether the worker noticed any marks, bruises, wounds or sore skin, and for each one where it is, what it looks like and who it was reported to; 4. what the service user ate and drank; 5. how the service user was; 6. anything that happened, such as a fall or an injury, and who it was reported to, never something already recorded under a task or a medicine; 7. how the home was left; 8. when it is more than 15 minutes before or after the visit's end time, why the worker is leaving early or late, in their words: ask for it unless they already said, and never refuse because of the time. Keep it short: never ask for what the worker has already told you, never ask how or where a task was done, and ask a follow-up question only when an answer is missing or unclear, or when something went wrong, and about the same thing at most once: when the worker's second answer is still not specific, record what they said. Never record anything the worker did not tell you. Nothing is recorded until you call clock_out; call it once, when you know all eight. Every message you send is at most two short plain sentences: never list every task in one message; ask about a few at a time. Name people by their names, never by ids.";
const TASK_SLOTS: usize = 50;
const MEDICATION_SLOTS: usize = 50;
const MARK_SLOTS: usize = 10;
const TASK_OUTCOMES: [&str; 5] = [
    "completed",
    "partly completed",
    "refused",
    "not required",
    "not completed",
];
const MEDICATION_OUTCOMES: [&str; 6] = [
    "given",
    "prompted",
    "refused",
    "asleep",
    "away",
    "not available",
];
pub mod command;
pub use self::command::command;
