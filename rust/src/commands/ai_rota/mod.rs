use crate::asset::list_file::AssetListFile;
use crate::asset::list_file::KIND_ASSET_LIST_FILE;
use crate::care::list_rota::CareListRota;
use crate::care::list_rota::KIND_CARE_LIST_ROTA;
use crate::care::list_shift::CareListShift;
use crate::care::list_shift::KIND_CARE_LIST_SHIFT;
use crate::care::list_slot::CareListSlot;
use crate::care::list_slot::KIND_CARE_LIST_SLOT;
use crate::care::list_whitelist::CareListWhitelist;
use crate::care::list_whitelist::KIND_CARE_LIST_WHITELIST;
use crate::care::validate_rota::CareValidateRotaDto;
use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::user::list_id::KIND_USER_LIST_ID;
use crate::user::list_id::UserListId;
use crate::user::list_meta::KIND_USER_LIST_META;
use crate::user::list_meta::UserListMeta;
use crate::user::list_personal::KIND_USER_LIST_PERSONAL;
use crate::user::list_personal::UserListPersonal;
use chrono::Timelike;
use std::fmt::Write;
const MAX_PROMPT_BYTES: usize = 65536;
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
const WRITE_FAILED: &str = "the rota could not be written as text";
const SYSTEM: &str = "You help a care manager with one day of a care rota. You are given the day's carers, visits and shifts. Answer questions from that data and from the tools. Change the rota only through the tools, and only when the manager asks for a change. A change is a proposal: nothing is saved until the manager saves it. After every change read the validator's verdict in the tool result, and when your change broke a rule, try to repair it. You cannot remove a shift. Times are 24 hour clock times written HH:MM. When you are done, answer in one or two short plain sentences: what you changed, or the answer to the question. Name people by their names, never by their ids.";
pub mod command;
pub use self::command::command;
