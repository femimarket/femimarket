use crate::care::list_rota::CareListRota;
use crate::care::list_shift::CareListShift;
use crate::care::list_shift::KIND_CARE_LIST_SHIFT;
use crate::care::validate_rota::CareValidateRotaDto;
use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::solver_service::SERVICE_USERS;
use crate::solver_service::STAFFS;
use crate::solver_service::ServiceUser;
use crate::solver_service::WHITELISTS;
const CHAN_CONTACT_SECONDS: u32 = 9 * 60 * 60;
const MAX_LATE_SECONDS: u32 = 15 * 60;
const SERVICE_USER_LIST: [&ServiceUser; 19] = [
    &SERVICE_USERS.chan,
    &SERVICE_USERS.gat,
    &SERVICE_USERS.gal,
    &SERVICE_USERS.jed,
    &SERVICE_USERS.jota,
    &SERVICE_USERS.jen,
    &SERVICE_USERS.julliet,
    &SERVICE_USERS.joy,
    &SERVICE_USERS.kay,
    &SERVICE_USERS.mana,
    &SERVICE_USERS.ray,
    &SERVICE_USERS.rhia,
    &SERVICE_USERS.sara,
    &SERVICE_USERS.wade,
    &SERVICE_USERS.evel,
    &SERVICE_USERS.kevi,
    &SERVICE_USERS.rama,
    &SERVICE_USERS.molly,
    &SERVICE_USERS.mays,
];
const STAFF_WHITELISTS: [(u64, &[u64]); 17] = [
    (STAFFS.ambi.id, WHITELISTS.ambi),
    (STAFFS.ari.id, WHITELISTS.ari),
    (STAFFS.bat.id, WHITELISTS.bat),
    (STAFFS.chid.id, WHITELISTS.chid),
    (STAFFS.dewa.id, WHITELISTS.dewa),
    (STAFFS.dian.id, WHITELISTS.dian),
    (STAFFS.lyn.id, WHITELISTS.lyn),
    (STAFFS.emma.id, WHITELISTS.emma),
    (STAFFS.freya.id, WHITELISTS.freya),
    (STAFFS.flor.id, WHITELISTS.flor),
    (STAFFS.gab.id, WHITELISTS.gab),
    (STAFFS.tina.id, WHITELISTS.tina),
    (STAFFS.lins.id, WHITELISTS.lins),
    (STAFFS.lisa.id, WHITELISTS.lisa),
    (STAFFS.sura.id, WHITELISTS.sura),
    (STAFFS.vict.id, WHITELISTS.vict),
    (STAFFS.manj.id, WHITELISTS.manj),
];
pub mod command;
pub use self::command::command;
