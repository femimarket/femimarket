pub mod care {
    use axum::body::Bytes;
    use axum::extract::State;
    use axum::http::StatusCode;
    use axum_extra::headers::authorization::Bearer;
    use axum_extra::headers::Authorization;
    use axum_extra::TypedHeader;

    use super::commands::serve::AppState;
    use super::db_service::DbService;
    use super::id_service::IdService;

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct CareListTask {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        pub user_id: u64,     // Offset 16..24 (8 bytes)
        pub slot_id: u64,     // Offset 24..32 (8 bytes)
        pub task_type: u8,    // Offset 32..33 (1 byte)
        _pad: [u8; 31],       // Offset 33..64 (31 bytes)
    }

    impl CareListTask {
        pub const TASK_TYPE_CETRIZINE_10MG_TABS: u8 = 0;
        pub const TASK_TYPE_THIAMINE_100MG: u8 = 1;
        pub const TASK_TYPE_LANSOPRAZOLE_30MG: u8 = 2;
        pub const TASK_TYPE_CODYDRAMOL: u8 = 3;
        pub const TASK_TYPE_LAMOTRIGINE: u8 = 4;
        pub const TASK_TYPE_VALACICLOVIR_500MG: u8 = 5;

        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_USER_ID: u32 = 1;
        pub const FIELD_SLOT_ID: u32 = 2;
        pub const FIELD_TASK_TYPE: u32 = 3;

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
                && Self::passes(ops, Self::FIELD_USER_ID, self.user_id, wanted.user_id)
                && Self::passes(ops, Self::FIELD_SLOT_ID, self.slot_id, wanted.slot_id)
                && Self::passes(ops, Self::FIELD_TASK_TYPE, self.task_type, wanted.task_type)
        }

        pub fn list_task(&mut self) {}

        pub fn post_list_task(&mut self) {}

        pub fn put_list_task(&mut self) {}

        pub fn patch_list_task_user_id(&mut self) {}

        pub fn patch_list_task_slot_id(&mut self) {}

        pub fn patch_list_task_task_type(&mut self) {}
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct CareListDoc {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        pub user_id: u64,     // Offset 16..24 (8 bytes)
        pub b_id: u64,        // Offset 24..32 (8 bytes)
        pub doc_type: u8,     // Offset 32..33 (1 byte)
        _pad: [u8; 31],       // Offset 33..64 (31 bytes)
    }

    impl CareListDoc {
        pub const DOC_TYPE_SLOT: u8 = 0;

        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_USER_ID: u32 = 1;
        pub const FIELD_B_ID: u32 = 2;
        pub const FIELD_DOC_TYPE: u32 = 3;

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
                && Self::passes(ops, Self::FIELD_USER_ID, self.user_id, wanted.user_id)
                && Self::passes(ops, Self::FIELD_B_ID, self.b_id, wanted.b_id)
                && Self::passes(ops, Self::FIELD_DOC_TYPE, self.doc_type, wanted.doc_type)
        }

        pub fn list_doc(&mut self) {}

        pub fn post_list_doc(&mut self) {}

        pub fn put_list_doc(&mut self) {}

        pub fn patch_list_doc_user_id(&mut self) {}

        pub fn patch_list_doc_b_id(&mut self) {}

        pub fn patch_list_doc_doc_type(&mut self) {}
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct CareListRota {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        pub user_id: u64,     // Offset 16..24 (8 bytes)
        /// milliseconds
        pub timestamp: u64,   // Offset 24..32 (8 bytes)
        _pad: [u8; 32],       // Offset 32..64 (32 bytes)
    }

    impl CareListRota {
        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_USER_ID: u32 = 1;
        pub const FIELD_TIMESTAMP: u32 = 2;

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
                && Self::passes(ops, Self::FIELD_USER_ID, self.user_id, wanted.user_id)
                && Self::passes(ops, Self::FIELD_TIMESTAMP, self.timestamp, wanted.timestamp)
        }

        pub fn list_rota(&mut self) {}

        #[tracing::instrument(
            skip_all,
            fields(
                user = tracing::field::Empty,
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_list_rota(
            State(state): State<AppState>,
            TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
            headers: axum::http::HeaderMap,
        ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
            let span = tracing::Span::current();
            let mut wanted: CareListRota = unsafe { std::mem::zeroed() };
            if let Some(filter) = headers.get("filter") {
                if filter.len() != 128 {
                    span.record("status", 400).record("message", tracing::field::display(format_args!("{} got {}", "FILTER_SIZE_MISMATCH: Expected exact 128 hex characters", filter.len())));
                    return Err((StatusCode::BAD_REQUEST, "FILTER_SIZE_MISMATCH: Expected exact 128 hex characters"));
                }
                hex::decode_to_slice(filter.as_bytes(), unsafe { std::slice::from_raw_parts_mut(&mut wanted as *mut CareListRota as *mut u8, 64) }).map_err(|error| {
                    span.record("status", 400).record("message", tracing::field::display(&error));
                    (StatusCode::BAD_REQUEST, "FILTER_NOT_HEX")
                })?;
            }
            let ops: u64 = unsafe { std::ptr::read_unaligned((&wanted as *const CareListRota as *const u8).add(8) as *const u64) };
            state.require(bearer.token(), &span, super::user::UserListId::MASK_USER_TYPE_MANAGEMENT | super::user::UserListId::MASK_USER_TYPE_STAFF, "only management and staff may list rotas").await?;
            let mut found: [std::mem::MaybeUninit<CareListRota>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let count = Self::handle_list_rota(state.database.as_ref(), &wanted, ops, &mut found).await.map_err(|error| {
                span.record("status", 500).record("message", error);
                (StatusCode::INTERNAL_SERVER_ERROR, error)
            })?;
            span.record("status", 200);
            Ok(axum::response::Response::new(axum::body::Body::from(unsafe { std::slice::from_raw_parts(found.as_ptr() as *const u8, count * std::mem::size_of::<CareListRota>()) }.to_vec())))
        }

        pub async fn handle_list_rota(db_service: &impl DbService, wanted: &CareListRota, ops: u64, found: &mut [std::mem::MaybeUninit<CareListRota>; 1000]) -> Result<usize, &'static str> {
            let count = db_service.filter1000(super::super::kind::KIND_CARE_LIST_ROTA, |care_list_rota: &CareListRota| care_list_rota.passes_filter(wanted, ops), found).await?;
            found[..count].iter_mut().for_each(|care_list_rota| unsafe { care_list_rota.assume_init_mut() }.list_rota());
            Ok(count)
        }

        pub fn post_list_rota(&mut self) {}

        pub fn put_list_rota(&mut self) {}

        pub fn patch_list_rota_user_id(&mut self) {}

        pub fn patch_list_rota_timestamp(&mut self) {}

        pub async fn handle_post_list_rota(db_service: &(impl DbService + IdService), body: CareListRota) -> Result<CareListRota, &'static str> {
            if body.timestamp != 0 {
                let mut found: [std::mem::MaybeUninit<CareListRota>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
                let count = db_service
                    .filter1000(super::super::kind::KIND_CARE_LIST_ROTA, |care_list_rota: &CareListRota| care_list_rota.timestamp != 0 && care_list_rota.timestamp / 86_400_000 == body.timestamp / 86_400_000, &mut found)
                    .await?;
                if count != 0 {
                    return Err("a rota is already published on that day");
                }
            }
            let next_id = db_service.next_id().await;
            let mut care_list_rota = body;
            care_list_rota.id = next_id.id();
            care_list_rota.kind = u16::from(super::super::kind::KIND_CARE_LIST_ROTA);
            db_service.create_with_id(unsafe { std::slice::from_raw_parts((&care_list_rota as *const CareListRota) as *const u8, std::mem::size_of::<CareListRota>()) }).await?;
            next_id.commit();
            care_list_rota.post_list_rota();
            Ok(care_list_rota)
        }

        pub async fn handle_put_list_rota(db_service: &impl DbService, body: CareListRota) -> Result<Option<()>, &'static str> {
            if body.timestamp != 0 {
                let mut found: [std::mem::MaybeUninit<CareListRota>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
                let count = db_service
                    .filter1000(super::super::kind::KIND_CARE_LIST_ROTA, |care_list_rota: &CareListRota| care_list_rota.timestamp != 0 && care_list_rota.timestamp / 86_400_000 == body.timestamp / 86_400_000 && care_list_rota.id != body.id, &mut found)
                    .await?;
                if count != 0 {
                    return Err("a rota is already published on that day");
                }
            }
            match db_service.id::<CareListRota>(body.id).await? {
                Some(_) => {
                    let mut care_list_rota = body;
                    care_list_rota.kind = u16::from(super::super::kind::KIND_CARE_LIST_ROTA);
                    care_list_rota.put_list_rota();
                    db_service.update_with_id(care_list_rota.id, unsafe { std::slice::from_raw_parts((&care_list_rota as *const CareListRota) as *const u8, std::mem::size_of::<CareListRota>()) }).await?;
                    Ok(Some(()))
                }
                None => Ok(None),
            }
        }

        pub async fn handle_patch_list_rota_timestamp(db_service: &impl DbService, id: u64, timestamp: u64) -> Result<Option<()>, &'static str> {
            if timestamp != 0 {
                let mut found: [std::mem::MaybeUninit<CareListRota>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
                let count = db_service
                    .filter1000(super::super::kind::KIND_CARE_LIST_ROTA, |care_list_rota: &CareListRota| care_list_rota.timestamp != 0 && care_list_rota.timestamp / 86_400_000 == timestamp / 86_400_000 && care_list_rota.id != id, &mut found)
                    .await?;
                if count != 0 {
                    return Err("a rota is already published on that day");
                }
            }
            match db_service.id::<CareListRota>(id).await? {
                Some(mut care_list_rota) => {
                    care_list_rota.timestamp = timestamp;
                    care_list_rota.patch_list_rota_timestamp();
                    db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&care_list_rota as *const CareListRota) as *const u8, std::mem::size_of::<CareListRota>()) }).await?;
                    Ok(Some(()))
                }
                None => Ok(None),
            }
        }
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct CareListWhitelist {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        pub staff_id: u64,    // Offset 16..24 (8 bytes)
        pub b_id: u64,        // Offset 24..32 (8 bytes)
        pub b_kind: u8,       // Offset 32..33 (1 byte)
        _pad: [u8; 31],       // Offset 33..64 (31 bytes)
    }

    impl CareListWhitelist {
        pub const B_KIND_SHIFT: u8 = 0;
        pub const B_KIND_STAFF: u8 = 1;

        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_STAFF_ID: u32 = 1;
        pub const FIELD_B_ID: u32 = 2;
        pub const FIELD_B_KIND: u32 = 3;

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
                && Self::passes(ops, Self::FIELD_STAFF_ID, self.staff_id, wanted.staff_id)
                && Self::passes(ops, Self::FIELD_B_ID, self.b_id, wanted.b_id)
                && Self::passes(ops, Self::FIELD_B_KIND, self.b_kind, wanted.b_kind)
        }

        pub fn list_whitelist(&mut self) {}

        pub fn post_list_whitelist(&mut self) {}

        pub fn put_list_whitelist(&mut self) {}

        pub fn patch_list_whitelist_staff_id(&mut self) {}

        pub fn patch_list_whitelist_b_id(&mut self) {}

        pub fn patch_list_whitelist_b_kind(&mut self) {}
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct CareListHoliday {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        pub staff_id: u64,    // Offset 16..24 (8 bytes)
        pub availability: u8, // Offset 24..25 (1 byte)
        pub is_on: u8,        // Offset 25..26 (1 byte)
        pub reason: [u8; 32], // Offset 26..58 (32 bytes)
        _pad: [u8; 6],        // Offset 58..64 (6 bytes)
    }

    impl CareListHoliday {
        pub const AVAILABILITY_MONDAY_MORNING: u8 = 0;
        pub const AVAILABILITY_MONDAY_LUNCH: u8 = 1;
        pub const AVAILABILITY_MONDAY_TEA: u8 = 2;
        pub const AVAILABILITY_MONDAY_EVENING: u8 = 3;
        pub const AVAILABILITY_MONDAY_NIGHT: u8 = 4;
        pub const AVAILABILITY_TUESDAY_MORNING: u8 = 5;
        pub const AVAILABILITY_TUESDAY_LUNCH: u8 = 6;
        pub const AVAILABILITY_TUESDAY_TEA: u8 = 7;
        pub const AVAILABILITY_TUESDAY_EVENING: u8 = 8;
        pub const AVAILABILITY_TUESDAY_NIGHT: u8 = 9;
        pub const AVAILABILITY_WEDNESDAY_MORNING: u8 = 10;
        pub const AVAILABILITY_WEDNESDAY_LUNCH: u8 = 11;
        pub const AVAILABILITY_WEDNESDAY_TEA: u8 = 12;
        pub const AVAILABILITY_WEDNESDAY_EVENING: u8 = 13;
        pub const AVAILABILITY_WEDNESDAY_NIGHT: u8 = 14;
        pub const AVAILABILITY_THURSDAY_MORNING: u8 = 15;
        pub const AVAILABILITY_THURSDAY_LUNCH: u8 = 16;
        pub const AVAILABILITY_THURSDAY_TEA: u8 = 17;
        pub const AVAILABILITY_THURSDAY_EVENING: u8 = 18;
        pub const AVAILABILITY_THURSDAY_NIGHT: u8 = 19;
        pub const AVAILABILITY_FRIDAY_MORNING: u8 = 20;
        pub const AVAILABILITY_FRIDAY_LUNCH: u8 = 21;
        pub const AVAILABILITY_FRIDAY_TEA: u8 = 22;
        pub const AVAILABILITY_FRIDAY_EVENING: u8 = 23;
        pub const AVAILABILITY_FRIDAY_NIGHT: u8 = 24;
        pub const AVAILABILITY_SATURDAY_MORNING: u8 = 25;
        pub const AVAILABILITY_SATURDAY_LUNCH: u8 = 26;
        pub const AVAILABILITY_SATURDAY_TEA: u8 = 27;
        pub const AVAILABILITY_SATURDAY_EVENING: u8 = 28;
        pub const AVAILABILITY_SATURDAY_NIGHT: u8 = 29;
        pub const AVAILABILITY_SUNDAY_MORNING: u8 = 30;
        pub const AVAILABILITY_SUNDAY_LUNCH: u8 = 31;
        pub const AVAILABILITY_SUNDAY_TEA: u8 = 32;
        pub const AVAILABILITY_SUNDAY_EVENING: u8 = 33;
        pub const AVAILABILITY_SUNDAY_NIGHT: u8 = 34;

        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;
        pub const OP_STARTS_WITH: u8 = 6;
        pub const OP_CONTAINS: u8 = 7;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_STAFF_ID: u32 = 1;
        pub const FIELD_AVAILABILITY: u32 = 2;
        pub const FIELD_IS_ON: u32 = 3;
        pub const FIELD_REASON: u32 = 4;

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

        pub fn passes_text<const N: usize>(
            ops: u64,
            field: u32,
            actual: &[u8; N],
            wanted: &[u8; N],
        ) -> bool {
            let actual_len = match actual.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            let wanted_len = match wanted.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_STARTS_WITH => actual[..actual_len].starts_with(&wanted[..wanted_len]),
                Self::OP_CONTAINS => {
                    wanted_len == 0
                        || actual[..actual_len]
                            .windows(wanted_len)
                            .any(|window| window == &wanted[..wanted_len])
                }
                _ => false,
            }
        }

        pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
            Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
                && Self::passes(ops, Self::FIELD_STAFF_ID, self.staff_id, wanted.staff_id)
                && Self::passes(
                    ops,
                    Self::FIELD_AVAILABILITY,
                    self.availability,
                    wanted.availability,
                )
                && Self::passes(ops, Self::FIELD_IS_ON, self.is_on, wanted.is_on)
                && Self::passes_text(ops, Self::FIELD_REASON, &self.reason, &wanted.reason)
        }

        pub fn list_holiday(&mut self) {}

        pub fn post_list_holiday(&mut self) {}

        pub fn put_list_holiday(&mut self) {}

        pub fn patch_list_holiday_staff_id(&mut self) {}

        pub fn patch_list_holiday_availability(&mut self) {}

        pub fn patch_list_holiday_is_on(&mut self) {}

        pub fn patch_list_holiday_reason(&mut self) {}
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct CareListSlot {
        pub id: u64,                      // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,                    // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6],             // Offset 10..16 (6 bytes - Header Total: 16B)
        pub user_id: u64,                 // Offset 16..24 (8 bytes)
        pub start_time: u16, // Offset 24..26 (2 bytes - minutes from midnight)
        pub end_time: u16,   // Offset 26..28 (2 bytes)
        pub duration_mins: u16, // Offset 28..30 (2 bytes)
        pub earliest_start: u16, // Offset 30..32 (2 bytes)
        pub latest_start: u16, // Offset 32..34 (2 bytes)
        pub ideal_start: u16, // Offset 34..36 (2 bytes)
        pub permissioned_from: u16, // Offset 36..38 (2 bytes)
        pub permissioned_to: u16, // Offset 38..40 (2 bytes)
        pub weight: u8,      // Offset 40..41 (1 byte - 0 unset)
        pub max_late_mins: u8, // Offset 41..42 (1 byte)
        pub max_early_leave_min: u8, // Offset 42..43 (1 byte)
        pub staffs_early_leave_count: u8, // Offset 43..44 (1 byte)
        pub staffs_required: u8, // Offset 44..45 (1 byte)
        pub availability: u8, // Offset 45..46 (1 byte)
        pub slot_type: u8,   // Offset 46..47 (1 byte)
        pub gender: u8,      // Offset 47..48 (1 byte)
        _pad: [u8; 16],      // Offset 48..64 (16 bytes)
    }

    impl CareListSlot {
        pub const AVAILABILITY_MONDAY_MORNING: u8 = 0;
        pub const AVAILABILITY_MONDAY_LUNCH: u8 = 1;
        pub const AVAILABILITY_MONDAY_TEA: u8 = 2;
        pub const AVAILABILITY_MONDAY_EVENING: u8 = 3;
        pub const AVAILABILITY_MONDAY_NIGHT: u8 = 4;
        pub const AVAILABILITY_TUESDAY_MORNING: u8 = 5;
        pub const AVAILABILITY_TUESDAY_LUNCH: u8 = 6;
        pub const AVAILABILITY_TUESDAY_TEA: u8 = 7;
        pub const AVAILABILITY_TUESDAY_EVENING: u8 = 8;
        pub const AVAILABILITY_TUESDAY_NIGHT: u8 = 9;
        pub const AVAILABILITY_WEDNESDAY_MORNING: u8 = 10;
        pub const AVAILABILITY_WEDNESDAY_LUNCH: u8 = 11;
        pub const AVAILABILITY_WEDNESDAY_TEA: u8 = 12;
        pub const AVAILABILITY_WEDNESDAY_EVENING: u8 = 13;
        pub const AVAILABILITY_WEDNESDAY_NIGHT: u8 = 14;
        pub const AVAILABILITY_THURSDAY_MORNING: u8 = 15;
        pub const AVAILABILITY_THURSDAY_LUNCH: u8 = 16;
        pub const AVAILABILITY_THURSDAY_TEA: u8 = 17;
        pub const AVAILABILITY_THURSDAY_EVENING: u8 = 18;
        pub const AVAILABILITY_THURSDAY_NIGHT: u8 = 19;
        pub const AVAILABILITY_FRIDAY_MORNING: u8 = 20;
        pub const AVAILABILITY_FRIDAY_LUNCH: u8 = 21;
        pub const AVAILABILITY_FRIDAY_TEA: u8 = 22;
        pub const AVAILABILITY_FRIDAY_EVENING: u8 = 23;
        pub const AVAILABILITY_FRIDAY_NIGHT: u8 = 24;
        pub const AVAILABILITY_SATURDAY_MORNING: u8 = 25;
        pub const AVAILABILITY_SATURDAY_LUNCH: u8 = 26;
        pub const AVAILABILITY_SATURDAY_TEA: u8 = 27;
        pub const AVAILABILITY_SATURDAY_EVENING: u8 = 28;
        pub const AVAILABILITY_SATURDAY_NIGHT: u8 = 29;
        pub const AVAILABILITY_SUNDAY_MORNING: u8 = 30;
        pub const AVAILABILITY_SUNDAY_LUNCH: u8 = 31;
        pub const AVAILABILITY_SUNDAY_TEA: u8 = 32;
        pub const AVAILABILITY_SUNDAY_EVENING: u8 = 33;
        pub const AVAILABILITY_SUNDAY_NIGHT: u8 = 34;
        pub const MASK_AVAILABILITY_NOT_AVAILABLE: u8 = 0x80;

        pub const SLOT_TYPE_BREAKFAST30: u8 = 0;
        pub const SLOT_TYPE_BREAKFAST45: u8 = 1;
        pub const SLOT_TYPE_BREAKFAST60: u8 = 2;
        pub const SLOT_TYPE_LUNCH30: u8 = 3;
        pub const SLOT_TYPE_LUNCH45: u8 = 4;
        pub const SLOT_TYPE_LUNCH60: u8 = 5;
        pub const SLOT_TYPE_TEA30: u8 = 6;
        pub const SLOT_TYPE_TEA45: u8 = 7;
        pub const SLOT_TYPE_TEA60: u8 = 8;
        pub const SLOT_TYPE_BEDTIME30: u8 = 9;
        pub const SLOT_TYPE_BEDTIME45: u8 = 10;
        pub const SLOT_TYPE_BEDTIME60: u8 = 11;
        pub const SLOT_TYPE_LONG_HOURS: u8 = 12;
        pub const SLOT_TYPE_WAKING_NIGHT: u8 = 13;
        pub const SLOT_TYPE_LIVE_IN: u8 = 14;

        pub const GENDER_FEMALE: u8 = 0;
        pub const GENDER_MALE: u8 = 1;

        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_USER_ID: u32 = 1;
        pub const FIELD_START_TIME: u32 = 2;
        pub const FIELD_END_TIME: u32 = 3;
        pub const FIELD_DURATION_MINS: u32 = 4;
        pub const FIELD_EARLIEST_START: u32 = 5;
        pub const FIELD_LATEST_START: u32 = 6;
        pub const FIELD_IDEAL_START: u32 = 7;
        pub const FIELD_PERMISSIONED_FROM: u32 = 8;
        pub const FIELD_PERMISSIONED_TO: u32 = 9;
        pub const FIELD_WEIGHT: u32 = 10;
        pub const FIELD_MAX_LATE_MINS: u32 = 11;
        pub const FIELD_MAX_EARLY_LEAVE_MIN: u32 = 12;
        pub const FIELD_STAFFS_EARLY_LEAVE_COUNT: u32 = 13;
        pub const FIELD_STAFFS_REQUIRED: u32 = 14;
        pub const FIELD_AVAILABILITY: u32 = 15;
        pub const FIELD_SLOT_TYPE: u32 = 16;
        pub const FIELD_GENDER: u32 = 17;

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
                && Self::passes(ops, Self::FIELD_USER_ID, self.user_id, wanted.user_id)
                && Self::passes(
                    ops,
                    Self::FIELD_START_TIME,
                    self.start_time,
                    wanted.start_time,
                )
                && Self::passes(ops, Self::FIELD_END_TIME, self.end_time, wanted.end_time)
                && Self::passes(
                    ops,
                    Self::FIELD_DURATION_MINS,
                    self.duration_mins,
                    wanted.duration_mins,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_EARLIEST_START,
                    self.earliest_start,
                    wanted.earliest_start,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_LATEST_START,
                    self.latest_start,
                    wanted.latest_start,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_IDEAL_START,
                    self.ideal_start,
                    wanted.ideal_start,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_PERMISSIONED_FROM,
                    self.permissioned_from,
                    wanted.permissioned_from,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_PERMISSIONED_TO,
                    self.permissioned_to,
                    wanted.permissioned_to,
                )
                && Self::passes(ops, Self::FIELD_WEIGHT, self.weight, wanted.weight)
                && Self::passes(
                    ops,
                    Self::FIELD_MAX_LATE_MINS,
                    self.max_late_mins,
                    wanted.max_late_mins,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_MAX_EARLY_LEAVE_MIN,
                    self.max_early_leave_min,
                    wanted.max_early_leave_min,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_STAFFS_EARLY_LEAVE_COUNT,
                    self.staffs_early_leave_count,
                    wanted.staffs_early_leave_count,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_STAFFS_REQUIRED,
                    self.staffs_required,
                    wanted.staffs_required,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_AVAILABILITY,
                    self.availability,
                    wanted.availability,
                )
                && Self::passes(ops, Self::FIELD_SLOT_TYPE, self.slot_type, wanted.slot_type)
                && Self::passes(ops, Self::FIELD_GENDER, self.gender, wanted.gender)
        }

        pub fn list_slot(&mut self) {}

        #[tracing::instrument(
            skip_all,
            fields(
                user = tracing::field::Empty,
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_list_slot(
            State(state): State<AppState>,
            TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
            headers: axum::http::HeaderMap,
        ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
            let span = tracing::Span::current();
            let mut wanted: CareListSlot = unsafe { std::mem::zeroed() };
            if let Some(filter) = headers.get("filter") {
                if filter.len() != 128 {
                    span.record("status", 400).record("message", tracing::field::display(format_args!("{} got {}", "FILTER_SIZE_MISMATCH: Expected exact 128 hex characters", filter.len())));
                    return Err((StatusCode::BAD_REQUEST, "FILTER_SIZE_MISMATCH: Expected exact 128 hex characters"));
                }
                hex::decode_to_slice(filter.as_bytes(), unsafe { std::slice::from_raw_parts_mut(&mut wanted as *mut CareListSlot as *mut u8, 64) }).map_err(|error| {
                    span.record("status", 400).record("message", tracing::field::display(&error));
                    (StatusCode::BAD_REQUEST, "FILTER_NOT_HEX")
                })?;
            }
            let ops: u64 = unsafe { std::ptr::read_unaligned((&wanted as *const CareListSlot as *const u8).add(8) as *const u64) };
            let user_list_id = state.require(bearer.token(), &span, super::user::UserListId::MASK_USER_TYPE_MANAGEMENT | super::user::UserListId::MASK_USER_TYPE_STAFF, "only management and staff may list slots").await?;
            let mut found: [std::mem::MaybeUninit<CareListSlot>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let count = Self::handle_list_slot(state.database.as_ref(), user_list_id.id, user_list_id.user_type, &wanted, ops, &mut found).await.map_err(|error| {
                span.record("status", 500).record("message", error);
                (StatusCode::INTERNAL_SERVER_ERROR, error)
            })?;
            span.record("status", 200);
            Ok(axum::response::Response::new(axum::body::Body::from(unsafe { std::slice::from_raw_parts(found.as_ptr() as *const u8, count * std::mem::size_of::<CareListSlot>()) }.to_vec())))
        }

        pub async fn handle_list_slot(
            db_service: &impl DbService,
            user_id: u64,
            user_type: u8,
            wanted: &CareListSlot,
            ops: u64,
            found: &mut [std::mem::MaybeUninit<CareListSlot>; 1000],
        ) -> Result<usize, &'static str> {
            let mut found_own: [std::mem::MaybeUninit<CareListShift>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let own_count = match user_type {
                super::user::UserListId::USER_TYPE_STAFF => {
                    db_service
                        .filter1000(super::super::kind::KIND_CARE_LIST_SHIFT, |care_list_shift: &CareListShift| care_list_shift.staff_id == user_id, &mut found_own)
                        .await?
                }
                _ => 0,
            };
            let own = unsafe { std::slice::from_raw_parts(found_own.as_ptr() as *const CareListShift, own_count) };
            let count = db_service
                .filter1000(
                    super::super::kind::KIND_CARE_LIST_SLOT,
                    |care_list_slot: &CareListSlot| {
                        care_list_slot.passes_filter(wanted, ops)
                            && (user_type != super::user::UserListId::USER_TYPE_STAFF || own.iter().any(|own_shift| own_shift.slot_id == care_list_slot.id))
                    },
                    found,
                )
                .await?;
            found[..count].iter_mut().for_each(|care_list_slot| unsafe { care_list_slot.assume_init_mut() }.list_slot());
            Ok(count)
        }

        pub fn get_list_slot(&mut self) {}

        pub fn post_list_slot(&mut self) {}

        pub fn put_list_slot(&mut self) {}

        pub fn patch_list_slot_user_id(&mut self) {}

        pub fn patch_list_slot_start_time(&mut self) {}

        pub fn patch_list_slot_end_time(&mut self) {}

        pub fn patch_list_slot_duration_mins(&mut self) {}

        pub fn patch_list_slot_earliest_start(&mut self) {}

        pub fn patch_list_slot_latest_start(&mut self) {}

        pub fn patch_list_slot_ideal_start(&mut self) {}

        pub fn patch_list_slot_permissioned_from(&mut self) {}

        pub fn patch_list_slot_permissioned_to(&mut self) {}

        pub fn patch_list_slot_weight(&mut self) {}

        pub fn patch_list_slot_max_late_mins(&mut self) {}

        pub fn patch_list_slot_max_early_leave_min(&mut self) {}

        pub fn patch_list_slot_staffs_early_leave_count(&mut self) {}

        pub fn patch_list_slot_staffs_required(&mut self) {}

        pub fn patch_list_slot_availability(&mut self) {}

        pub fn patch_list_slot_slot_type(&mut self) {}

        pub fn patch_list_slot_gender(&mut self) {}
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct CareListWeight {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        pub weight_penalty_uncovered_high_priority_multiplier: f64, // Offset 16..24 (8 bytes)
        pub weight_min_same_client_gap_mins: i32, // Offset 24..28 (4 bytes)
        pub weight_penalty_non_preferred_worker: i32, // Offset 28..32 (4 bytes)
        pub weight_penalty_partial_double_up: i32, // Offset 32..36 (4 bytes)
        pub weight_penalty_per_minute_early_leave: i32, // Offset 36..40 (4 bytes)
        pub weight_penalty_per_minute_late: i32, // Offset 40..44 (4 bytes)
        pub weight_penalty_per_minute_permissioned_stretch: i32, // Offset 44..48 (4 bytes)
        pub weight_penalty_per_minute_start_moved: i32, // Offset 48..52 (4 bytes)
        pub weight_penalty_per_minute_travel: i32, // Offset 52..56 (4 bytes)
        pub weight_penalty_per_taxi_journey: i32, // Offset 56..60 (4 bytes)
        pub weight_penalty_uncovered_visit: i32, // Offset 60..64 (4 bytes)
    }

    impl CareListWeight {
        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_WEIGHT_PENALTY_UNCOVERED_HIGH_PRIORITY_MULTIPLIER: u32 = 1;
        pub const FIELD_WEIGHT_MIN_SAME_CLIENT_GAP_MINS: u32 = 2;
        pub const FIELD_WEIGHT_PENALTY_NON_PREFERRED_WORKER: u32 = 3;
        pub const FIELD_WEIGHT_PENALTY_PARTIAL_DOUBLE_UP: u32 = 4;
        pub const FIELD_WEIGHT_PENALTY_PER_MINUTE_EARLY_LEAVE: u32 = 5;
        pub const FIELD_WEIGHT_PENALTY_PER_MINUTE_LATE: u32 = 6;
        pub const FIELD_WEIGHT_PENALTY_PER_MINUTE_PERMISSIONED_STRETCH: u32 = 7;
        pub const FIELD_WEIGHT_PENALTY_PER_MINUTE_START_MOVED: u32 = 8;
        pub const FIELD_WEIGHT_PENALTY_PER_MINUTE_TRAVEL: u32 = 9;
        pub const FIELD_WEIGHT_PENALTY_PER_TAXI_JOURNEY: u32 = 10;
        pub const FIELD_WEIGHT_PENALTY_UNCOVERED_VISIT: u32 = 11;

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
                && Self::passes(
                    ops,
                    Self::FIELD_WEIGHT_PENALTY_UNCOVERED_HIGH_PRIORITY_MULTIPLIER,
                    self.weight_penalty_uncovered_high_priority_multiplier,
                    wanted.weight_penalty_uncovered_high_priority_multiplier,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_WEIGHT_MIN_SAME_CLIENT_GAP_MINS,
                    self.weight_min_same_client_gap_mins,
                    wanted.weight_min_same_client_gap_mins,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_WEIGHT_PENALTY_NON_PREFERRED_WORKER,
                    self.weight_penalty_non_preferred_worker,
                    wanted.weight_penalty_non_preferred_worker,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_WEIGHT_PENALTY_PARTIAL_DOUBLE_UP,
                    self.weight_penalty_partial_double_up,
                    wanted.weight_penalty_partial_double_up,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_WEIGHT_PENALTY_PER_MINUTE_EARLY_LEAVE,
                    self.weight_penalty_per_minute_early_leave,
                    wanted.weight_penalty_per_minute_early_leave,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_WEIGHT_PENALTY_PER_MINUTE_LATE,
                    self.weight_penalty_per_minute_late,
                    wanted.weight_penalty_per_minute_late,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_WEIGHT_PENALTY_PER_MINUTE_PERMISSIONED_STRETCH,
                    self.weight_penalty_per_minute_permissioned_stretch,
                    wanted.weight_penalty_per_minute_permissioned_stretch,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_WEIGHT_PENALTY_PER_MINUTE_START_MOVED,
                    self.weight_penalty_per_minute_start_moved,
                    wanted.weight_penalty_per_minute_start_moved,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_WEIGHT_PENALTY_PER_MINUTE_TRAVEL,
                    self.weight_penalty_per_minute_travel,
                    wanted.weight_penalty_per_minute_travel,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_WEIGHT_PENALTY_PER_TAXI_JOURNEY,
                    self.weight_penalty_per_taxi_journey,
                    wanted.weight_penalty_per_taxi_journey,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_WEIGHT_PENALTY_UNCOVERED_VISIT,
                    self.weight_penalty_uncovered_visit,
                    wanted.weight_penalty_uncovered_visit,
                )
        }

        pub fn list_weight(&mut self) {}

        pub fn post_list_weight(&mut self) {}

        pub fn put_list_weight(&mut self) {}

        pub fn patch_list_weight_weight_penalty_uncovered_high_priority_multiplier(&mut self) {}

        pub fn patch_list_weight_weight_min_same_client_gap_mins(&mut self) {}

        pub fn patch_list_weight_weight_penalty_non_preferred_worker(&mut self) {}

        pub fn patch_list_weight_weight_penalty_partial_double_up(&mut self) {}

        pub fn patch_list_weight_weight_penalty_per_minute_early_leave(&mut self) {}

        pub fn patch_list_weight_weight_penalty_per_minute_late(&mut self) {}

        pub fn patch_list_weight_weight_penalty_per_minute_permissioned_stretch(&mut self) {}

        pub fn patch_list_weight_weight_penalty_per_minute_start_moved(&mut self) {}

        pub fn patch_list_weight_weight_penalty_per_minute_travel(&mut self) {}

        pub fn patch_list_weight_weight_penalty_per_taxi_journey(&mut self) {}

        pub fn patch_list_weight_weight_penalty_uncovered_visit(&mut self) {}
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct CareListShift {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        pub rota_id: u64,     // Offset 16..24 (8 bytes)
        pub staff_id: u64,    // Offset 24..32 (8 bytes)
        pub slot_id: u64,     // Offset 32..40 (8 bytes)
        pub start_time: u32,  // Offset 40..44 (4 bytes)
        pub end_time: u32,    // Offset 44..48 (4 bytes)
        pub status: u8,       // Offset 48..49 (1 byte)
        _pad: [u8; 15],       // Offset 49..64 (15 bytes)
    }

    impl CareListShift {
        pub const STATUS_FALSE: u8 = 0;
        pub const STATUS_TRUE: u8 = 1;

        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_ROTA_ID: u32 = 1;
        pub const FIELD_STAFF_ID: u32 = 2;
        pub const FIELD_SLOT_ID: u32 = 3;
        pub const FIELD_START_TIME: u32 = 4;
        pub const FIELD_END_TIME: u32 = 5;
        pub const FIELD_STATUS: u32 = 6;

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
                && Self::passes(ops, Self::FIELD_ROTA_ID, self.rota_id, wanted.rota_id)
                && Self::passes(ops, Self::FIELD_STAFF_ID, self.staff_id, wanted.staff_id)
                && Self::passes(ops, Self::FIELD_SLOT_ID, self.slot_id, wanted.slot_id)
                && Self::passes(
                    ops,
                    Self::FIELD_START_TIME,
                    self.start_time,
                    wanted.start_time,
                )
                && Self::passes(ops, Self::FIELD_END_TIME, self.end_time, wanted.end_time)
                && Self::passes(ops, Self::FIELD_STATUS, self.status, wanted.status)
        }

        pub fn list_shift(&mut self) {}

        pub fn get_list_shift(&mut self) {}

        pub fn post_list_shift(&mut self) {}

        pub fn put_list_shift(&mut self) {}

        pub fn patch_list_shift_rota_id(&mut self) {}

        pub fn patch_list_shift_staff_id(&mut self) {}

        pub fn patch_list_shift_slot_id(&mut self) {}

        pub fn patch_list_shift_start_time(&mut self) {}

        pub fn patch_list_shift_end_time(&mut self) {}

        pub fn patch_list_shift_status(&mut self) {}

        #[tracing::instrument(
            skip_all,
            fields(
                user = tracing::field::Empty,
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_list_shift(
            State(state): State<AppState>,
            TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
            headers: axum::http::HeaderMap,
        ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
            let span = tracing::Span::current();
            let mut wanted: CareListShift = unsafe { std::mem::zeroed() };
            if let Some(filter) = headers.get("filter") {
                hex::decode_to_slice(filter.as_bytes(), unsafe { std::slice::from_raw_parts_mut(&mut wanted as *mut CareListShift as *mut u8, std::mem::size_of::<CareListShift>()) }).map_err(|error| {
                    span.record("status", 400).record("message", tracing::field::display(&error));
                    (StatusCode::BAD_REQUEST, "FILTER_NOT_HEX")
                })?;
            }
            let ops: u64 = unsafe { std::ptr::read_unaligned((&wanted as *const CareListShift as *const u8).add(8) as *const u64) };
            let user_list_id = state.require(bearer.token(), &span, super::user::UserListId::MASK_USER_TYPE_MANAGEMENT | super::user::UserListId::MASK_USER_TYPE_STAFF, "only management and staff may list shifts").await?;
            let mut found: [std::mem::MaybeUninit<CareListShift>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let count = Self::handle_list_shift(state.database.as_ref(), user_list_id.id, user_list_id.user_type, &wanted, ops, &mut found).await.map_err(|error| {
                span.record("status", 500).record("message", error);
                (StatusCode::INTERNAL_SERVER_ERROR, error)
            })?;
            span.record("status", 200);
            Ok(axum::response::Response::new(axum::body::Body::from(unsafe { std::slice::from_raw_parts(found.as_ptr() as *const u8, count * std::mem::size_of::<CareListShift>()) }.to_vec())))
        }

        pub async fn handle_list_shift(
            db_service: &impl DbService,
            user_id: u64,
            user_type: u8,
            wanted: &CareListShift,
            ops: u64,
            found: &mut [std::mem::MaybeUninit<CareListShift>; 1000],
        ) -> Result<usize, &'static str> {
            let mut found_own: [std::mem::MaybeUninit<CareListShift>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let own_count = match user_type {
                super::user::UserListId::USER_TYPE_STAFF => {
                    db_service
                        .filter1000(super::super::kind::KIND_CARE_LIST_SHIFT, |care_list_shift: &CareListShift| care_list_shift.passes_filter(wanted, ops) && care_list_shift.staff_id == user_id, &mut found_own)
                        .await?
                }
                _ => 0,
            };
            let own = unsafe { std::slice::from_raw_parts(found_own.as_ptr() as *const CareListShift, own_count) };
            let count = db_service
                .filter1000(
                    super::super::kind::KIND_CARE_LIST_SHIFT,
                    |care_list_shift: &CareListShift| {
                        care_list_shift.passes_filter(wanted, ops)
                            && (user_type != super::user::UserListId::USER_TYPE_STAFF || own.iter().any(|own_shift| own_shift.rota_id == care_list_shift.rota_id && own_shift.slot_id == care_list_shift.slot_id))
                    },
                    found,
                )
                .await?;
            found[..count].iter_mut().for_each(|care_list_shift| unsafe { care_list_shift.assume_init_mut() }.list_shift());
            Ok(count)
        }
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct CareListTravel {
        pub id: u64,           // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,         // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6],  // Offset 10..16 (6 bytes - Header Total: 16B)
        pub from_user_id: u64, // Offset 16..24 (8 bytes)
        pub to_user_id: u64,   // Offset 24..32 (8 bytes)
        pub car: u8,           // Offset 32..33 (1 byte)
        pub bike: u8,          // Offset 33..34 (1 byte)
        pub walk: u8,          // Offset 34..35 (1 byte)
        pub transit: u8,       // Offset 35..36 (1 byte)
        _pad: [u8; 28],        // Offset 36..64 (28 bytes)
    }

    impl CareListTravel {
        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_FROM_USER_ID: u32 = 1;
        pub const FIELD_TO_USER_ID: u32 = 2;
        pub const FIELD_CAR: u32 = 3;
        pub const FIELD_BIKE: u32 = 4;
        pub const FIELD_WALK: u32 = 5;
        pub const FIELD_TRANSIT: u32 = 6;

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
                && Self::passes(
                    ops,
                    Self::FIELD_FROM_USER_ID,
                    self.from_user_id,
                    wanted.from_user_id,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_TO_USER_ID,
                    self.to_user_id,
                    wanted.to_user_id,
                )
                && Self::passes(ops, Self::FIELD_CAR, self.car, wanted.car)
                && Self::passes(ops, Self::FIELD_BIKE, self.bike, wanted.bike)
                && Self::passes(ops, Self::FIELD_WALK, self.walk, wanted.walk)
                && Self::passes(ops, Self::FIELD_TRANSIT, self.transit, wanted.transit)
        }

        pub fn list_travel(&mut self) {}

        pub fn post_list_travel(&mut self) {}

        pub fn put_list_travel(&mut self) {}

        pub fn patch_list_travel_from_user_id(&mut self) {}

        pub fn patch_list_travel_to_user_id(&mut self) {}

        pub fn patch_list_travel_car(&mut self) {}

        pub fn patch_list_travel_bike(&mut self) {}

        pub fn patch_list_travel_walk(&mut self) {}

        pub fn patch_list_travel_transit(&mut self) {}
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct CareListNearbyShiftDto {
        pub id: u64,
        pub min: u32,
        pub max: u32,
        pub postcode: [u8; 10],
        _pad: [u8; 38],
    }

    impl CareListNearbyShiftDto {
        #[tracing::instrument(
            skip_all,
            fields(
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_list_nearby_shift(
            State(state): State<AppState>,
            body: Bytes,
        ) -> Result<String, (StatusCode, &'static str)> {
            let span = tracing::Span::current();
            if body.len() != 64 {
                span.record("status", 400).record("message", tracing::field::display(format_args!("PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride, got {}", body.len())));
                return Err((StatusCode::BAD_REQUEST, "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride"));
            }
            let care_list_nearby_shift_dto: CareListNearbyShiftDto = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const CareListNearbyShiftDto) };
            let postcode = String::from_utf8_lossy(&care_list_nearby_shift_dto.postcode).trim_end_matches('\0').to_string();
            let travel_url = std::env::var("TRAVEL_URL").map_err(|error| {
                span.record("status", 500).record("message", tracing::field::display(&error));
                (StatusCode::INTERNAL_SERVER_ERROR, "TRAVEL_URL is not set")
            })?;
            Self::handle_list_nearby_shift(
                state.database.as_ref(),
                &travel_url,
                &postcode,
                care_list_nearby_shift_dto.min as i32,
                care_list_nearby_shift_dto.max as i32,
            )
            .await
            .map_err(|error| {
                span.record("status", 500).record("message", error);
                (StatusCode::INTERNAL_SERVER_ERROR, error)
            })
        }

        pub async fn handle_list_nearby_shift(
            db_service: &impl super::db_service::DbService,
            travel_url: &str,
            postcode: &str,
            min: i32,
            max: i32,
        ) -> Result<String, &'static str> {
            Ok("".to_string())
        }
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct CareValidateRotaDto {
        /// 1 saves the rota and its shifts after a validation that passes, 0 validates only
        pub save: u8,
        _pad: [u8; 63],
    }

    impl CareValidateRotaDto {
        pub const SAVE_FALSE: u8 = 0;
        pub const SAVE_TRUE: u8 = 1;

        pub const MAX_BYTES: usize = 224_000;

        #[tracing::instrument(
            skip_all,
            fields(
                user = tracing::field::Empty,
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_validate_rota(
            State(state): State<AppState>,
            TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
            body: Bytes,
        ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
            let span = tracing::Span::current();
            let user_list_id = state.require(bearer.token(), &span, super::user::UserListId::MASK_USER_TYPE_MANAGEMENT, "only management may validate a rota").await?;
            let answer = Self::handle_validate_rota(state.database.as_ref(), user_list_id.id, &body).await.map_err(|(status, error)| {
                span.record("status", status.as_u16()).record("message", tracing::field::display(format_args!("{error}, got {} bytes", body.len())));
                (status, error)
            })?;
            span.record("status", 200);
            Ok(axum::response::Response::new(axum::body::Body::from(answer)))
        }

        pub async fn handle_validate_rota(db_service: &(impl DbService + IdService), user_id: u64, body: &[u8]) -> Result<Vec<u8>, (StatusCode, &'static str)> {
            if body.len() < 128 || body.len() % 64 != 0 {
                return Err((StatusCode::BAD_REQUEST, "PAYLOAD_SIZE_MISMATCH: Expected contiguous non-zero 64-byte stride"));
            }
            let care_validate_rota_dto: CareValidateRotaDto = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const CareValidateRotaDto) };
            if care_validate_rota_dto.save != Self::SAVE_FALSE && care_validate_rota_dto.save != Self::SAVE_TRUE {
                return Err((StatusCode::UNPROCESSABLE_ENTITY, "INVALID_SAVE: save must be 0 (SAVE_FALSE) or 1 (SAVE_TRUE)"));
            }
            let body = &body[64..];
            let len = body.len();
            if len > Self::MAX_BYTES {
                return Err((StatusCode::PAYLOAD_TOO_LARGE, "PAYLOAD_TOO_LARGE: Exceeds 3,500 shift upper bound (224KB)"));
            }
            for stride in body.chunks_exact(64) {
                let shift: CareListShift = unsafe { std::ptr::read_unaligned(stride.as_ptr() as *const CareListShift) };
                if shift.start_time >= shift.end_time {
                    return Err((StatusCode::UNPROCESSABLE_ENTITY, "INVALID_SHIFT_TIME: start_time must be strictly before end_time"));
                }
                if shift.status != CareListShift::STATUS_FALSE && shift.status != CareListShift::STATUS_TRUE {
                    return Err((StatusCode::UNPROCESSABLE_ENTITY, "INVALID_SHIFT_STATUS: status must be 0 (STATUS_FALSE) or 1 (STATUS_TRUE)"));
                }
            }
            let mut found: [std::mem::MaybeUninit<CareListShift>; Self::MAX_BYTES / 64] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            unsafe { std::ptr::copy_nonoverlapping(body.as_ptr(), found.as_mut_ptr() as *mut u8, len) };
            match super::commands::validate_rota::command(db_service, user_id, care_validate_rota_dto.save, unsafe { std::slice::from_raw_parts(found.as_ptr() as *const CareListShift, len / 64) }).await {
                Ok(Some(care_list_rota)) => Ok(unsafe { std::slice::from_raw_parts((&care_list_rota as *const CareListRota) as *const u8, std::mem::size_of::<CareListRota>()) }.to_vec()),
                Ok(None) => Ok(Vec::new()),
                Err(error) => Err((StatusCode::UNPROCESSABLE_ENTITY, error)),
            }
        }
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct CareAiRotaDto {
        pub asset_id: u64,
        pub rota_id: u64,
        pub availability: u8,
        _pad: [u8; 47],
    }

    impl CareAiRotaDto {
        #[tracing::instrument(
            skip_all,
            fields(
                user = tracing::field::Empty,
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_ai_rota(
            State(state): State<AppState>,
            TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
            body: Bytes,
        ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
            let span = tracing::Span::current();
            if body.len() != 64 {
                span.record("status", 400).record("message", tracing::field::display(format_args!("PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride, got {}", body.len())));
                return Err((StatusCode::BAD_REQUEST, "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride"));
            }
            let care_ai_rota_dto: CareAiRotaDto = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const CareAiRotaDto) };
            let user_list_id = state.require(bearer.token(), &span, super::user::UserListId::MASK_USER_TYPE_MANAGEMENT, "only management may ask the rota ai").await?;
            let answer = Self::handle_ai_rota(state.database.as_ref(), &state.media_dir, &state.anthropic_url, &state.anthropic_api_key, &state.anthropic_model, user_list_id.id, care_ai_rota_dto)
                .await
                .map_err(|error| {
                    span.record("status", 500).record("message", error);
                    (StatusCode::INTERNAL_SERVER_ERROR, error)
                })?;
            span.record("status", 200);
            Ok(axum::response::Response::new(axum::body::Body::from(answer)))
        }

        pub async fn handle_ai_rota(
            db_service: &(impl DbService + IdService),
            media_dir: &str,
            anthropic_url: &str,
            anthropic_api_key: &str,
            anthropic_model: &str,
            user_id: u64,
            care_ai_rota_dto: CareAiRotaDto,
        ) -> Result<Vec<u8>, &'static str> {
            super::commands::ai_rota::command(db_service, media_dir, anthropic_url, anthropic_api_key, anthropic_model, user_id, care_ai_rota_dto.asset_id, care_ai_rota_dto.rota_id, care_ai_rota_dto.availability).await
        }
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct CareAiClockInDto {
        /// the carer's clock-in chat; the carer's reply on it holds what they said
        pub post_id: u64,
        pub shift_id: u64,
        pub lat: f64,
        pub lon: f64,
        /// a photo of the carer; 0 for none
        pub photo_asset_id: u64,
        _pad: [u8; 24],
    }

    impl CareAiClockInDto {
        #[tracing::instrument(
            skip_all,
            fields(
                user = tracing::field::Empty,
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_ai_clock_in(
            State(state): State<AppState>,
            TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
            body: Bytes,
        ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
            let span = tracing::Span::current();
            if body.len() != 64 {
                span.record("status", 400).record("message", tracing::field::display(format_args!("PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride, got {}", body.len())));
                return Err((StatusCode::BAD_REQUEST, "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride"));
            }
            let care_ai_clock_in_dto: CareAiClockInDto = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const CareAiClockInDto) };
            let user_list_id = state.require(bearer.token(), &span, super::user::UserListId::MASK_USER_TYPE_STAFF | super::user::UserListId::MASK_USER_TYPE_MANAGEMENT, "only staff and management may clock in").await?;
            Self::handle_ai_clock_in(state.database.as_ref(), &state.media_dir, &state.anthropic_url, &state.anthropic_api_key, &state.anthropic_model, user_list_id.id, care_ai_clock_in_dto)
                .await
                .map_err(|error| {
                    span.record("status", 500).record("message", error);
                    (StatusCode::INTERNAL_SERVER_ERROR, error)
                })?;
            span.record("status", 200);
            Ok(axum::response::Response::new(axum::body::Body::empty()))
        }

        pub async fn handle_ai_clock_in(
            db_service: &(impl DbService + IdService),
            media_dir: &str,
            anthropic_url: &str,
            anthropic_api_key: &str,
            anthropic_model: &str,
            user_id: u64,
            care_ai_clock_in_dto: CareAiClockInDto,
        ) -> Result<(), &'static str> {
            super::commands::ai_clock_in::command(db_service, media_dir, anthropic_url, anthropic_api_key, anthropic_model, user_id, care_ai_clock_in_dto.post_id, care_ai_clock_in_dto.shift_id, care_ai_clock_in_dto.lat, care_ai_clock_in_dto.lon, care_ai_clock_in_dto.photo_asset_id).await
        }
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct CareAiClockOutDto {
        /// the carer's clock-out chat; the carer's reply on it holds what they said
        pub post_id: u64,
        pub shift_id: u64,
        pub lat: f64,
        pub lon: f64,
        /// a photo of the carer; 0 for none
        pub photo_asset_id: u64,
        _pad: [u8; 24],
    }

    impl CareAiClockOutDto {
        #[tracing::instrument(
            skip_all,
            fields(
                user = tracing::field::Empty,
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_ai_clock_out(
            State(state): State<AppState>,
            TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
            body: Bytes,
        ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
            let span = tracing::Span::current();
            if body.len() != 64 {
                span.record("status", 400).record("message", tracing::field::display(format_args!("PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride, got {}", body.len())));
                return Err((StatusCode::BAD_REQUEST, "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride"));
            }
            let care_ai_clock_out_dto: CareAiClockOutDto = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const CareAiClockOutDto) };
            let user_list_id = state.require(bearer.token(), &span, super::user::UserListId::MASK_USER_TYPE_STAFF | super::user::UserListId::MASK_USER_TYPE_MANAGEMENT, "only staff and management may clock out").await?;
            Self::handle_ai_clock_out(state.database.as_ref(), &state.media_dir, &state.anthropic_url, &state.anthropic_api_key, &state.anthropic_model, user_list_id.id, care_ai_clock_out_dto)
                .await
                .map_err(|error| {
                    span.record("status", 500).record("message", error);
                    (StatusCode::INTERNAL_SERVER_ERROR, error)
                })?;
            span.record("status", 200);
            Ok(axum::response::Response::new(axum::body::Body::empty()))
        }

        pub async fn handle_ai_clock_out(
            db_service: &(impl DbService + IdService),
            media_dir: &str,
            anthropic_url: &str,
            anthropic_api_key: &str,
            anthropic_model: &str,
            user_id: u64,
            care_ai_clock_out_dto: CareAiClockOutDto,
        ) -> Result<(), &'static str> {
            super::commands::ai_clock_out::command(db_service, media_dir, anthropic_url, anthropic_api_key, anthropic_model, user_id, care_ai_clock_out_dto.post_id, care_ai_clock_out_dto.shift_id, care_ai_clock_out_dto.lat, care_ai_clock_out_dto.lon, care_ai_clock_out_dto.photo_asset_id).await
        }
    }
}

pub mod chat {
    use axum::body::Bytes;
    use axum::extract::State;
    use axum::http::StatusCode;
    use axum_extra::headers::authorization::Bearer;
    use axum_extra::headers::Authorization;
    use axum_extra::TypedHeader;

    use super::asset::AssetListFile;
    use super::commands::serve::AppState;
    use super::db_service::DbService;
    use super::id_service::IdService;

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ChatListPost {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        pub user_id: u64,     // Offset 16..24 (8 bytes)
        /// what the chat is for: clock in, clock out or the rota app
        pub post_type: u8,    // Offset 24..25 (1 byte)
        _post_type_pad: [u8; 7], // Offset 25..32 (7 bytes)
        /// when the post was posted, UTC milliseconds; the server sets it on create
        pub timestamp: u64,   // Offset 32..40 (8 bytes)
        _pad: [u8; 24],       // Offset 40..64 (24 bytes)
    }

    impl ChatListPost {
        pub const POST_TYPE_CLOCK_IN: u8 = 0;
        pub const POST_TYPE_CLOCK_OUT: u8 = 1;
        pub const POST_TYPE_ROTA: u8 = 2;
        pub const POST_TYPE_STAFF: u8 = 3;

        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_USER_ID: u32 = 1;
        pub const FIELD_POST_TYPE: u32 = 2;
        pub const FIELD_TIMESTAMP: u32 = 3;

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
                && Self::passes(ops, Self::FIELD_USER_ID, self.user_id, wanted.user_id)
                && Self::passes(ops, Self::FIELD_POST_TYPE, self.post_type, wanted.post_type)
                && Self::passes(ops, Self::FIELD_TIMESTAMP, self.timestamp, wanted.timestamp)
        }

        pub fn list_post(&mut self) {}

        pub fn post_list_post(&mut self) {}

        pub fn put_list_post(&mut self) {}

        pub fn patch_list_post_user_id(&mut self) {}

        pub fn patch_list_post_post_type(&mut self) {}

        pub fn patch_list_post_timestamp(&mut self) {}

        #[tracing::instrument(
            skip_all,
            fields(
                user = tracing::field::Empty,
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_list_post(
            State(state): State<AppState>,
            TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
            headers: axum::http::HeaderMap,
        ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
            let span = tracing::Span::current();
            let mut wanted: ChatListPost = unsafe { std::mem::zeroed() };
            if let Some(filter) = headers.get("filter") {
                hex::decode_to_slice(filter.as_bytes(), unsafe { std::slice::from_raw_parts_mut(&mut wanted as *mut ChatListPost as *mut u8, std::mem::size_of::<ChatListPost>()) }).map_err(|error| {
                    span.record("status", 400).record("message", tracing::field::display(&error));
                    (StatusCode::BAD_REQUEST, "FILTER_NOT_HEX")
                })?;
            }
            let ops: u64 = unsafe { std::ptr::read_unaligned((&wanted as *const ChatListPost as *const u8).add(8) as *const u64) };
            let user_list_id = state.require(bearer.token(), &span, super::user::UserListId::MASK_USER_TYPE_MANAGEMENT | super::user::UserListId::MASK_USER_TYPE_STAFF, "only management and staff may list posts").await?;
            let mut found: [std::mem::MaybeUninit<ChatListPost>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let count = Self::handle_list_post(state.database.as_ref(), user_list_id.id, user_list_id.user_type, &wanted, ops, &mut found).await.map_err(|error| {
                span.record("status", 500).record("message", error);
                (StatusCode::INTERNAL_SERVER_ERROR, error)
            })?;
            span.record("status", 200);
            Ok(axum::response::Response::new(axum::body::Body::from(unsafe { std::slice::from_raw_parts(found.as_ptr() as *const u8, count * std::mem::size_of::<ChatListPost>()) }.to_vec())))
        }

        pub async fn handle_list_post(
            db_service: &impl DbService,
            user_id: u64,
            user_type: u8,
            wanted: &ChatListPost,
            ops: u64,
            found: &mut [std::mem::MaybeUninit<ChatListPost>; 1000],
        ) -> Result<usize, &'static str> {
            let mut found_invites: [std::mem::MaybeUninit<super::graph::GraphListLink>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let invite_count = match user_type {
                super::user::UserListId::USER_TYPE_STAFF => db_service.filter1000(super::super::kind::KIND_GRAPH_LIST_LINK, |link: &super::graph::GraphListLink| link.link_type == super::graph::GraphListLink::LINK_TYPE_CHAT_LIST_POST_RECIPIENT && link.b_id == user_id, &mut found_invites).await?,
                _ => 0,
            };
            if invite_count == 1000 {
                return Err("a read of 1,000 invites is cut short");
            }
            let invites = unsafe { std::slice::from_raw_parts(found_invites.as_ptr() as *const super::graph::GraphListLink, invite_count) };
            let count = db_service
                .filter1000(
                    super::super::kind::KIND_CHAT_LIST_POST,
                    |chat_list_post: &ChatListPost| chat_list_post.passes_filter(wanted, ops) && (user_type != super::user::UserListId::USER_TYPE_STAFF || chat_list_post.user_id == user_id || invites.iter().any(|invite| invite.a_id == chat_list_post.id)),
                    found,
                )
                .await?;
            found[..count].iter_mut().for_each(|chat_list_post| unsafe { chat_list_post.assume_init_mut() }.list_post());
            Ok(count)
        }

        #[tracing::instrument(
            skip_all,
            fields(
                user = tracing::field::Empty,
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_post_list_post(
            State(state): State<AppState>,
            TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
            body: Bytes,
        ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
            let span = tracing::Span::current();
            if body.len() != std::mem::size_of::<ChatListPost>() {
                span.record("status", 400).record("message", tracing::field::display(format_args!("PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride, got {}", body.len())));
                return Err((StatusCode::BAD_REQUEST, "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride"));
            }
            let user_list_id = state.require(bearer.token(), &span, super::user::UserListId::MASK_USER_TYPE_MANAGEMENT | super::user::UserListId::MASK_USER_TYPE_STAFF, "only management and staff may create posts").await?;
            let chat_list_post = Self::handle_post_list_post(state.database.as_ref(), user_list_id.id, user_list_id.user_type, unsafe { std::ptr::read_unaligned(body.as_ptr() as *const ChatListPost) }).await.map_err(|error| {
                span.record("status", 500).record("message", error);
                (StatusCode::INTERNAL_SERVER_ERROR, error)
            })?;
            span.record("status", 200);
            Ok(axum::response::Response::new(axum::body::Body::from(unsafe { std::slice::from_raw_parts(&chat_list_post as *const ChatListPost as *const u8, std::mem::size_of::<ChatListPost>()) }.to_vec())))
        }

        pub async fn handle_post_list_post(
            db_service: &(impl DbService + IdService),
            user_id: u64,
            user_type: u8,
            body: ChatListPost,
        ) -> Result<ChatListPost, &'static str> {
            if user_type == super::user::UserListId::USER_TYPE_STAFF && body.user_id != user_id {
                return Err("staff may create only their own posts");
            }
            let next_id = db_service.next_id().await;
            let mut chat_list_post = body;
            chat_list_post.id = next_id.id();
            chat_list_post.kind = u16::from(super::super::kind::KIND_CHAT_LIST_POST);
            chat_list_post.timestamp = chrono::Utc::now().timestamp_millis() as u64;
            db_service.create_with_id(unsafe { std::slice::from_raw_parts((&chat_list_post as *const ChatListPost) as *const u8, std::mem::size_of::<ChatListPost>()) }).await?;
            next_id.commit();
            chat_list_post.post_list_post();
            Ok(chat_list_post)
        }
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ChatListReply {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        pub post_id: u64,     // Offset 16..24 (8 bytes)
        pub user_id: u64,     // Offset 24..32 (8 bytes)
        pub asset_id: u64,    // Offset 32..40 (8 bytes)
        _pad: [u8; 24],       // Offset 40..64 (24 bytes)
    }

    impl ChatListReply {
        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_POST_ID: u32 = 1;
        pub const FIELD_USER_ID: u32 = 2;
        pub const FIELD_ASSET_ID: u32 = 3;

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
                && Self::passes(ops, Self::FIELD_POST_ID, self.post_id, wanted.post_id)
                && Self::passes(ops, Self::FIELD_USER_ID, self.user_id, wanted.user_id)
                && Self::passes(ops, Self::FIELD_ASSET_ID, self.asset_id, wanted.asset_id)
        }

        pub fn list_reply(&mut self) {}

        pub fn post_list_reply(&mut self) {}

        pub fn put_list_reply(&mut self) {}

        pub fn patch_list_reply_post_id(&mut self) {}

        pub fn patch_list_reply_user_id(&mut self) {}

        pub fn patch_list_reply_asset_id(&mut self) {}

        #[tracing::instrument(
            skip_all,
            fields(
                user = tracing::field::Empty,
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_list_reply(
            State(state): State<AppState>,
            TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
            headers: axum::http::HeaderMap,
        ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
            let span = tracing::Span::current();
            let mut wanted: ChatListReply = unsafe { std::mem::zeroed() };
            if let Some(filter) = headers.get("filter") {
                hex::decode_to_slice(filter.as_bytes(), unsafe { std::slice::from_raw_parts_mut(&mut wanted as *mut ChatListReply as *mut u8, std::mem::size_of::<ChatListReply>()) }).map_err(|error| {
                    span.record("status", 400).record("message", tracing::field::display(&error));
                    (StatusCode::BAD_REQUEST, "FILTER_NOT_HEX")
                })?;
            }
            let ops: u64 = unsafe { std::ptr::read_unaligned((&wanted as *const ChatListReply as *const u8).add(8) as *const u64) };
            let user_list_id = state.require(bearer.token(), &span, super::user::UserListId::MASK_USER_TYPE_MANAGEMENT | super::user::UserListId::MASK_USER_TYPE_STAFF, "only management and staff may list replies").await?;
            let mut found: [std::mem::MaybeUninit<ChatListReply>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let count = Self::handle_list_reply(state.database.as_ref(), user_list_id.id, user_list_id.user_type, &wanted, ops, &mut found).await.map_err(|error| {
                span.record("status", 500).record("message", error);
                (StatusCode::INTERNAL_SERVER_ERROR, error)
            })?;
            span.record("status", 200);
            Ok(axum::response::Response::new(axum::body::Body::from(unsafe { std::slice::from_raw_parts(found.as_ptr() as *const u8, count * std::mem::size_of::<ChatListReply>()) }.to_vec())))
        }

        pub async fn handle_list_reply(
            db_service: &impl DbService,
            user_id: u64,
            user_type: u8,
            wanted: &ChatListReply,
            ops: u64,
            found: &mut [std::mem::MaybeUninit<ChatListReply>; 1000],
        ) -> Result<usize, &'static str> {
            let mut found_own: [std::mem::MaybeUninit<ChatListPost>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let own_count = match user_type {
                super::user::UserListId::USER_TYPE_STAFF => db_service.filter1000(super::super::kind::KIND_CHAT_LIST_POST, |chat_list_post: &ChatListPost| chat_list_post.user_id == user_id, &mut found_own).await?,
                _ => 0,
            };
            let own = unsafe { std::slice::from_raw_parts(found_own.as_ptr() as *const ChatListPost, own_count) };
            let mut found_invites: [std::mem::MaybeUninit<super::graph::GraphListLink>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let invite_count = match user_type {
                super::user::UserListId::USER_TYPE_STAFF => db_service.filter1000(super::super::kind::KIND_GRAPH_LIST_LINK, |link: &super::graph::GraphListLink| link.link_type == super::graph::GraphListLink::LINK_TYPE_CHAT_LIST_POST_RECIPIENT && link.b_id == user_id, &mut found_invites).await?,
                _ => 0,
            };
            if own_count == 1000 || invite_count == 1000 {
                return Err("a read of 1,000 posts or invites is cut short");
            }
            let invites = unsafe { std::slice::from_raw_parts(found_invites.as_ptr() as *const super::graph::GraphListLink, invite_count) };
            let count = db_service
                .filter1000(
                    super::super::kind::KIND_CHAT_LIST_REPLY,
                    |chat_list_reply: &ChatListReply| {
                        chat_list_reply.passes_filter(wanted, ops)
                            && (user_type != super::user::UserListId::USER_TYPE_STAFF || own.iter().any(|own_post| own_post.id == chat_list_reply.post_id) || invites.iter().any(|invite| invite.a_id == chat_list_reply.post_id))
                    },
                    found,
                )
                .await?;
            found[..count].iter_mut().for_each(|chat_list_reply| unsafe { chat_list_reply.assume_init_mut() }.list_reply());
            Ok(count)
        }

        #[tracing::instrument(
            skip_all,
            fields(
                user = tracing::field::Empty,
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_post_list_reply(
            State(state): State<AppState>,
            TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
            body: Bytes,
        ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
            let span = tracing::Span::current();
            if body.len() != std::mem::size_of::<ChatListReply>() {
                span.record("status", 400).record("message", tracing::field::display(format_args!("PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride, got {}", body.len())));
                return Err((StatusCode::BAD_REQUEST, "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride"));
            }
            let user_list_id = state.require(bearer.token(), &span, super::user::UserListId::MASK_USER_TYPE_MANAGEMENT | super::user::UserListId::MASK_USER_TYPE_STAFF, "only management and staff may create replies").await?;
            let chat_list_reply = Self::handle_post_list_reply(state.database.as_ref(), user_list_id.id, user_list_id.user_type, unsafe { std::ptr::read_unaligned(body.as_ptr() as *const ChatListReply) }).await.map_err(|error| {
                span.record("status", 500).record("message", error);
                (StatusCode::INTERNAL_SERVER_ERROR, error)
            })?;
            span.record("status", 200);
            Ok(axum::response::Response::new(axum::body::Body::from(unsafe { std::slice::from_raw_parts(&chat_list_reply as *const ChatListReply as *const u8, std::mem::size_of::<ChatListReply>()) }.to_vec())))
        }

        pub async fn handle_post_list_reply(
            db_service: &(impl DbService + IdService),
            user_id: u64,
            user_type: u8,
            body: ChatListReply,
        ) -> Result<ChatListReply, &'static str> {
            if user_type == super::user::UserListId::USER_TYPE_STAFF {
                let post = match db_service.id::<ChatListPost>(body.post_id).await? {
                    Some(post) if post.kind == u16::from(super::super::kind::KIND_CHAT_LIST_POST) && body.user_id == user_id => post,
                    _ => return Err("staff may reply only as themselves on their own or invited posts"),
                };
                let mut found_invites: [std::mem::MaybeUninit<super::graph::GraphListLink>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
                let invited = db_service
                    .filter1000(super::super::kind::KIND_GRAPH_LIST_LINK, |link: &super::graph::GraphListLink| link.link_type == super::graph::GraphListLink::LINK_TYPE_CHAT_LIST_POST_RECIPIENT && link.a_id == post.id && link.b_id == user_id, &mut found_invites)
                    .await?;
                if post.user_id != user_id && invited == 0 {
                    return Err("staff may reply only as themselves on their own or invited posts");
                }
            }
            let next_id = db_service.next_id().await;
            let mut chat_list_reply = body;
            chat_list_reply.id = next_id.id();
            chat_list_reply.kind = u16::from(super::super::kind::KIND_CHAT_LIST_REPLY);
            db_service.create_with_id(unsafe { std::slice::from_raw_parts((&chat_list_reply as *const ChatListReply) as *const u8, std::mem::size_of::<ChatListReply>()) }).await?;
            next_id.commit();
            chat_list_reply.post_list_reply();
            Ok(chat_list_reply)
        }
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ChatListRead {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        pub user_id: u64,     // Offset 16..24 (8 bytes)
        pub post_id: u64,     // Offset 24..32 (8 bytes)
        /// the time of the last comment this person has seen in the post, UTC milliseconds
        pub timestamp: u64,   // Offset 32..40 (8 bytes)
        _pad: [u8; 24],       // Offset 40..64 (24 bytes)
    }

    impl ChatListRead {
        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_USER_ID: u32 = 1;
        pub const FIELD_POST_ID: u32 = 2;
        pub const FIELD_TIMESTAMP: u32 = 3;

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
                && Self::passes(ops, Self::FIELD_USER_ID, self.user_id, wanted.user_id)
                && Self::passes(ops, Self::FIELD_POST_ID, self.post_id, wanted.post_id)
                && Self::passes(ops, Self::FIELD_TIMESTAMP, self.timestamp, wanted.timestamp)
        }

        pub fn list_read(&mut self) {}

        pub fn post_list_read(&mut self) {}

        pub fn put_list_read(&mut self) {}

        pub fn patch_list_read_user_id(&mut self) {}

        pub fn patch_list_read_post_id(&mut self) {}

        pub fn patch_list_read_timestamp(&mut self) {}

        #[tracing::instrument(
            skip_all,
            fields(
                user = tracing::field::Empty,
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_list_read(
            State(state): State<AppState>,
            TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
            headers: axum::http::HeaderMap,
        ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
            let span = tracing::Span::current();
            let mut wanted: ChatListRead = unsafe { std::mem::zeroed() };
            if let Some(filter) = headers.get("filter") {
                hex::decode_to_slice(filter.as_bytes(), unsafe { std::slice::from_raw_parts_mut(&mut wanted as *mut ChatListRead as *mut u8, std::mem::size_of::<ChatListRead>()) }).map_err(|error| {
                    span.record("status", 400).record("message", tracing::field::display(&error));
                    (StatusCode::BAD_REQUEST, "FILTER_NOT_HEX")
                })?;
            }
            let ops: u64 = unsafe { std::ptr::read_unaligned((&wanted as *const ChatListRead as *const u8).add(8) as *const u64) };
            let user_list_id = state.require(bearer.token(), &span, super::user::UserListId::MASK_USER_TYPE_MANAGEMENT | super::user::UserListId::MASK_USER_TYPE_STAFF, "only management and staff may list reads").await?;
            let mut found: [std::mem::MaybeUninit<ChatListRead>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let count = Self::handle_list_read(state.database.as_ref(), user_list_id.id, user_list_id.user_type, &wanted, ops, &mut found).await.map_err(|error| {
                span.record("status", 500).record("message", error);
                (StatusCode::INTERNAL_SERVER_ERROR, error)
            })?;
            span.record("status", 200);
            Ok(axum::response::Response::new(axum::body::Body::from(unsafe { std::slice::from_raw_parts(found.as_ptr() as *const u8, count * std::mem::size_of::<ChatListRead>()) }.to_vec())))
        }

        pub async fn handle_list_read(
            db_service: &impl DbService,
            user_id: u64,
            user_type: u8,
            wanted: &ChatListRead,
            ops: u64,
            found: &mut [std::mem::MaybeUninit<ChatListRead>; 1000],
        ) -> Result<usize, &'static str> {
            let count = db_service
                .filter1000(
                    super::super::kind::KIND_CHAT_LIST_READ,
                    |chat_list_read: &ChatListRead| chat_list_read.passes_filter(wanted, ops) && (user_type != super::user::UserListId::USER_TYPE_STAFF || chat_list_read.user_id == user_id),
                    found,
                )
                .await?;
            found[..count].iter_mut().for_each(|chat_list_read| unsafe { chat_list_read.assume_init_mut() }.list_read());
            Ok(count)
        }

        #[tracing::instrument(
            skip_all,
            fields(
                user = tracing::field::Empty,
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_post_list_read(
            State(state): State<AppState>,
            TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
            body: Bytes,
        ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
            let span = tracing::Span::current();
            if body.len() != std::mem::size_of::<ChatListRead>() {
                span.record("status", 400).record("message", tracing::field::display(format_args!("PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride, got {}", body.len())));
                return Err((StatusCode::BAD_REQUEST, "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride"));
            }
            let user_list_id = state.require(bearer.token(), &span, super::user::UserListId::MASK_USER_TYPE_MANAGEMENT | super::user::UserListId::MASK_USER_TYPE_STAFF, "only management and staff may create reads").await?;
            let chat_list_read = Self::handle_post_list_read(state.database.as_ref(), user_list_id.id, user_list_id.user_type, unsafe { std::ptr::read_unaligned(body.as_ptr() as *const ChatListRead) }).await.map_err(|error| {
                span.record("status", 500).record("message", error);
                (StatusCode::INTERNAL_SERVER_ERROR, error)
            })?;
            span.record("status", 200);
            Ok(axum::response::Response::new(axum::body::Body::from(unsafe { std::slice::from_raw_parts(&chat_list_read as *const ChatListRead as *const u8, std::mem::size_of::<ChatListRead>()) }.to_vec())))
        }

        pub async fn handle_post_list_read(
            db_service: &(impl DbService + IdService),
            user_id: u64,
            user_type: u8,
            body: ChatListRead,
        ) -> Result<ChatListRead, &'static str> {
            let post = match db_service.id::<ChatListPost>(body.post_id).await? {
                Some(post) if post.kind == u16::from(super::super::kind::KIND_CHAT_LIST_POST) => post,
                _ => return Err("no such post"),
            };
            if user_type == super::user::UserListId::USER_TYPE_STAFF {
                let mut found_invites: [std::mem::MaybeUninit<super::graph::GraphListLink>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
                let invited = db_service
                    .filter1000(super::super::kind::KIND_GRAPH_LIST_LINK, |link: &super::graph::GraphListLink| link.link_type == super::graph::GraphListLink::LINK_TYPE_CHAT_LIST_POST_RECIPIENT && link.a_id == post.id && link.b_id == user_id, &mut found_invites)
                    .await?;
                if body.user_id != user_id || (post.user_id != user_id && invited == 0) {
                    return Err("staff may create only their own reads, on their own or invited posts");
                }
            }
            let mut found: [std::mem::MaybeUninit<ChatListRead>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let existing = db_service.filter1000(super::super::kind::KIND_CHAT_LIST_READ, |chat_list_read: &ChatListRead| chat_list_read.user_id == body.user_id && chat_list_read.post_id == body.post_id, &mut found).await?;
            if existing != 0 {
                return Err("this person already has a read on this post");
            }
            let next_id = db_service.next_id().await;
            let mut chat_list_read = body;
            chat_list_read.id = next_id.id();
            chat_list_read.kind = u16::from(super::super::kind::KIND_CHAT_LIST_READ);
            db_service.create_with_id(unsafe { std::slice::from_raw_parts((&chat_list_read as *const ChatListRead) as *const u8, std::mem::size_of::<ChatListRead>()) }).await?;
            next_id.commit();
            chat_list_read.post_list_read();
            Ok(chat_list_read)
        }

        #[tracing::instrument(
            skip_all,
            fields(
                user = tracing::field::Empty,
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_patch_list_read_timestamp(
            State(state): State<AppState>,
            TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
            body: Bytes,
        ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
            let span = tracing::Span::current();
            if body.len() != std::mem::size_of::<u64>() + std::mem::size_of::<u64>() {
                span.record("status", 400).record("message", tracing::field::display(format_args!("PAYLOAD_SIZE_MISMATCH: Expected exact 16 byte stride, got {}", body.len())));
                return Err((StatusCode::BAD_REQUEST, "PAYLOAD_SIZE_MISMATCH: Expected exact 16 byte stride"));
            }
            let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
            let timestamp: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr().add(std::mem::size_of::<u64>()) as *const u64) };
            let user_list_id = state.require(bearer.token(), &span, super::user::UserListId::MASK_USER_TYPE_MANAGEMENT | super::user::UserListId::MASK_USER_TYPE_STAFF, "only management and staff may patch reads").await?;
            Self::handle_patch_list_read_timestamp(state.database.as_ref(), user_list_id.id, user_list_id.user_type, id, timestamp)
                .await
                .map_err(|error| {
                    span.record("status", 500).record("message", error);
                    (StatusCode::INTERNAL_SERVER_ERROR, error)
                })?
                .ok_or_else(|| {
                    span.record("status", 404).record("message", tracing::field::display(&id));
                    (StatusCode::NOT_FOUND, "no read")
                })?;
            span.record("status", 200);
            Ok(axum::response::Response::new(axum::body::Body::empty()))
        }

        pub async fn handle_patch_list_read_timestamp(db_service: &impl DbService, user_id: u64, user_type: u8, id: u64, timestamp: u64) -> Result<Option<()>, &'static str> {
            match db_service.id::<ChatListRead>(id).await? {
                Some(mut chat_list_read) if chat_list_read.kind == u16::from(super::super::kind::KIND_CHAT_LIST_READ) => {
                    if user_type == super::user::UserListId::USER_TYPE_STAFF && chat_list_read.user_id != user_id {
                        return Err("staff may patch only their own reads");
                    }
                    chat_list_read.timestamp = timestamp;
                    chat_list_read.patch_list_read_timestamp();
                    db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&chat_list_read as *const ChatListRead) as *const u8, std::mem::size_of::<ChatListRead>()) }).await?;
                    Ok(Some(()))
                }
                _ => Ok(None),
            }
        }
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ChatPin {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        pub user_id: u64,     // Offset 16..24 (8 bytes)
        pub post_id: u64,     // Offset 24..32 (8 bytes)
        /// 1 pinned, 0 unpinned
        pub pinned: u8,       // Offset 32..33 (1 byte)
        _pad: [u8; 31],       // Offset 33..64 (31 bytes)
    }

    impl ChatPin {
        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_USER_ID: u32 = 1;
        pub const FIELD_POST_ID: u32 = 2;
        pub const FIELD_PINNED: u32 = 3;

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
                && Self::passes(ops, Self::FIELD_USER_ID, self.user_id, wanted.user_id)
                && Self::passes(ops, Self::FIELD_POST_ID, self.post_id, wanted.post_id)
                && Self::passes(ops, Self::FIELD_PINNED, self.pinned, wanted.pinned)
        }

        pub fn pin(&mut self) {}

        pub fn post_pin(&mut self) {}

        pub fn put_pin(&mut self) {}

        pub fn patch_pin_user_id(&mut self) {}

        pub fn patch_pin_post_id(&mut self) {}

        pub fn patch_pin_pinned(&mut self) {}

        #[tracing::instrument(
            skip_all,
            fields(
                user = tracing::field::Empty,
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_pin(
            State(state): State<AppState>,
            TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
            headers: axum::http::HeaderMap,
        ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
            let span = tracing::Span::current();
            let mut wanted: ChatPin = unsafe { std::mem::zeroed() };
            if let Some(filter) = headers.get("filter") {
                hex::decode_to_slice(filter.as_bytes(), unsafe { std::slice::from_raw_parts_mut(&mut wanted as *mut ChatPin as *mut u8, std::mem::size_of::<ChatPin>()) }).map_err(|error| {
                    span.record("status", 400).record("message", tracing::field::display(&error));
                    (StatusCode::BAD_REQUEST, "FILTER_NOT_HEX")
                })?;
            }
            let ops: u64 = unsafe { std::ptr::read_unaligned((&wanted as *const ChatPin as *const u8).add(8) as *const u64) };
            let user_list_id = state.require(bearer.token(), &span, super::user::UserListId::MASK_USER_TYPE_MANAGEMENT | super::user::UserListId::MASK_USER_TYPE_STAFF, "only management and staff may list pins").await?;
            let mut found: [std::mem::MaybeUninit<ChatPin>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let count = Self::handle_pin(state.database.as_ref(), user_list_id.id, user_list_id.user_type, &wanted, ops, &mut found).await.map_err(|error| {
                span.record("status", 500).record("message", error);
                (StatusCode::INTERNAL_SERVER_ERROR, error)
            })?;
            span.record("status", 200);
            Ok(axum::response::Response::new(axum::body::Body::from(unsafe { std::slice::from_raw_parts(found.as_ptr() as *const u8, count * std::mem::size_of::<ChatPin>()) }.to_vec())))
        }

        pub async fn handle_pin(
            db_service: &impl DbService,
            user_id: u64,
            user_type: u8,
            wanted: &ChatPin,
            ops: u64,
            found: &mut [std::mem::MaybeUninit<ChatPin>; 1000],
        ) -> Result<usize, &'static str> {
            let count = db_service
                .filter1000(
                    super::super::kind::KIND_CHAT_PIN,
                    |chat_pin: &ChatPin| chat_pin.passes_filter(wanted, ops) && (user_type != super::user::UserListId::USER_TYPE_STAFF || chat_pin.user_id == user_id),
                    found,
                )
                .await?;
            found[..count].iter_mut().for_each(|chat_pin| unsafe { chat_pin.assume_init_mut() }.pin());
            Ok(count)
        }

        #[tracing::instrument(
            skip_all,
            fields(
                user = tracing::field::Empty,
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_post_pin(
            State(state): State<AppState>,
            TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
            body: Bytes,
        ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
            let span = tracing::Span::current();
            if body.len() != std::mem::size_of::<ChatPin>() {
                span.record("status", 400).record("message", tracing::field::display(format_args!("PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride, got {}", body.len())));
                return Err((StatusCode::BAD_REQUEST, "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride"));
            }
            let user_list_id = state.require(bearer.token(), &span, super::user::UserListId::MASK_USER_TYPE_MANAGEMENT | super::user::UserListId::MASK_USER_TYPE_STAFF, "only management and staff may create pins").await?;
            let chat_pin = Self::handle_post_pin(state.database.as_ref(), user_list_id.id, user_list_id.user_type, unsafe { std::ptr::read_unaligned(body.as_ptr() as *const ChatPin) }).await.map_err(|error| {
                span.record("status", 500).record("message", error);
                (StatusCode::INTERNAL_SERVER_ERROR, error)
            })?;
            span.record("status", 200);
            Ok(axum::response::Response::new(axum::body::Body::from(unsafe { std::slice::from_raw_parts(&chat_pin as *const ChatPin as *const u8, std::mem::size_of::<ChatPin>()) }.to_vec())))
        }

        pub async fn handle_post_pin(
            db_service: &(impl DbService + IdService),
            user_id: u64,
            user_type: u8,
            body: ChatPin,
        ) -> Result<ChatPin, &'static str> {
            let post = match db_service.id::<ChatListPost>(body.post_id).await? {
                Some(post) if post.kind == u16::from(super::super::kind::KIND_CHAT_LIST_POST) => post,
                _ => return Err("no such post"),
            };
            if user_type == super::user::UserListId::USER_TYPE_STAFF {
                let mut found_invites: [std::mem::MaybeUninit<super::graph::GraphListLink>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
                let invited = db_service
                    .filter1000(super::super::kind::KIND_GRAPH_LIST_LINK, |link: &super::graph::GraphListLink| link.link_type == super::graph::GraphListLink::LINK_TYPE_CHAT_LIST_POST_RECIPIENT && link.a_id == post.id && link.b_id == user_id, &mut found_invites)
                    .await?;
                if body.user_id != user_id || (post.user_id != user_id && invited == 0) {
                    return Err("staff may create only their own pins, on their own or invited posts");
                }
            }
            let mut found: [std::mem::MaybeUninit<ChatPin>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let existing = db_service.filter1000(super::super::kind::KIND_CHAT_PIN, |chat_pin: &ChatPin| chat_pin.user_id == body.user_id && chat_pin.post_id == body.post_id, &mut found).await?;
            if existing != 0 {
                return Err("this person already has a pin on this post");
            }
            let next_id = db_service.next_id().await;
            let mut chat_pin = body;
            chat_pin.id = next_id.id();
            chat_pin.kind = u16::from(super::super::kind::KIND_CHAT_PIN);
            db_service.create_with_id(unsafe { std::slice::from_raw_parts((&chat_pin as *const ChatPin) as *const u8, std::mem::size_of::<ChatPin>()) }).await?;
            next_id.commit();
            chat_pin.post_pin();
            Ok(chat_pin)
        }

        #[tracing::instrument(
            skip_all,
            fields(
                user = tracing::field::Empty,
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_patch_pin_pinned(
            State(state): State<AppState>,
            TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
            body: Bytes,
        ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
            let span = tracing::Span::current();
            if body.len() != std::mem::size_of::<u64>() + std::mem::size_of::<u8>() {
                span.record("status", 400).record("message", tracing::field::display(format_args!("PAYLOAD_SIZE_MISMATCH: Expected exact 9 byte stride, got {}", body.len())));
                return Err((StatusCode::BAD_REQUEST, "PAYLOAD_SIZE_MISMATCH: Expected exact 9 byte stride"));
            }
            let id: u64 = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const u64) };
            let pinned: u8 = body[std::mem::size_of::<u64>()];
            let user_list_id = state.require(bearer.token(), &span, super::user::UserListId::MASK_USER_TYPE_MANAGEMENT | super::user::UserListId::MASK_USER_TYPE_STAFF, "only management and staff may patch pins").await?;
            Self::handle_patch_pin_pinned(state.database.as_ref(), user_list_id.id, user_list_id.user_type, id, pinned)
                .await
                .map_err(|error| {
                    span.record("status", 500).record("message", error);
                    (StatusCode::INTERNAL_SERVER_ERROR, error)
                })?
                .ok_or_else(|| {
                    span.record("status", 404).record("message", tracing::field::display(&id));
                    (StatusCode::NOT_FOUND, "no pin")
                })?;
            span.record("status", 200);
            Ok(axum::response::Response::new(axum::body::Body::empty()))
        }

        pub async fn handle_patch_pin_pinned(db_service: &impl DbService, user_id: u64, user_type: u8, id: u64, pinned: u8) -> Result<Option<()>, &'static str> {
            match db_service.id::<ChatPin>(id).await? {
                Some(mut chat_pin) if chat_pin.kind == u16::from(super::super::kind::KIND_CHAT_PIN) => {
                    if user_type == super::user::UserListId::USER_TYPE_STAFF && chat_pin.user_id != user_id {
                        return Err("staff may patch only their own pins");
                    }
                    chat_pin.pinned = pinned;
                    chat_pin.patch_pin_pinned();
                    db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&chat_pin as *const ChatPin) as *const u8, std::mem::size_of::<ChatPin>()) }).await?;
                    Ok(Some(()))
                }
                _ => Ok(None),
            }
        }
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ChatReplyDto {
        /// the post the message is written in
        pub post_id: u64,
        /// the schema the message follows, a `GraphListLink` link type: `LINK_TYPE_ASSET_TYPE_TEXT_CHAT_REPLY`
        pub link_type: u8,
        _pad: [u8; 55],
    }

    impl ChatReplyDto {
        #[tracing::instrument(
            skip_all,
            fields(
                user = tracing::field::Empty,
                file = tracing::field::Empty,
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_reply(
            State(state): State<AppState>,
            TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
            mut multipart: axum::extract::Multipart,
        ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
            use futures::TryStreamExt;
            let span = tracing::Span::current();
            let user_list_id = state.require(bearer.token(), &span, super::user::UserListId::MASK_USER_TYPE_MANAGEMENT | super::user::UserListId::MASK_USER_TYPE_STAFF, "only management and staff may write in a chat").await?;
            let mut sent = None;
            while let Ok(Some(field)) = multipart.next_field().await {
                if field.name() == Some("file") {
                    let chat_reply_dto = match sent {
                        Some(chat_reply_dto) => chat_reply_dto,
                        None => {
                            span.record("status", 400).record("message", "no 'dto' field before the 'file' field");
                            return Err((StatusCode::BAD_REQUEST, "no 'dto' field before the 'file' field"));
                        }
                    };
                    let comment = Self::handle_reply(state.database.as_ref(), &state.media_dir, user_list_id.id, user_list_id.user_type, chat_reply_dto, tokio_util::io::StreamReader::new(field.map_err(std::io::Error::other)))
                        .await
                        .map_err(|error| {
                            span.record("status", 500).record("message", error);
                            (StatusCode::INTERNAL_SERVER_ERROR, error)
                        })?;
                    span.record("status", 200);
                    return Ok(axum::response::Response::new(axum::body::Body::from(comment)));
                }
                if field.name() == Some("dto") {
                    let bytes = field.bytes().await.map_err(|error| {
                        span.record("status", 400).record("message", tracing::field::display(&error));
                        (StatusCode::BAD_REQUEST, "the 'dto' part could not be read")
                    })?;
                    if bytes.len() != std::mem::size_of::<ChatReplyDto>() {
                        span.record("status", 400).record("message", tracing::field::display(format_args!("PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride, got {}", bytes.len())));
                        return Err((StatusCode::BAD_REQUEST, "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride"));
                    }
                    sent = Some(unsafe { std::ptr::read_unaligned(bytes.as_ptr() as *const ChatReplyDto) });
                }
            }
            span.record("status", 400).record("message", "no 'file' field in the form");
            Err((StatusCode::BAD_REQUEST, "no 'file' field in the form"))
        }

        pub async fn handle_reply(
            db_service: &(impl DbService + IdService),
            media_dir: &str,
            user_id: u64,
            user_type: u8,
            chat_reply_dto: ChatReplyDto,
            reader: impl tokio::io::AsyncRead + Unpin,
        ) -> Result<String, &'static str> {
            const MAX_MESSAGE_BYTES: u64 = 65536;
            if chat_reply_dto.link_type != super::graph::GraphListLink::LINK_TYPE_ASSET_TYPE_TEXT_CHAT_REPLY {
                return Err("a chat message follows the chat reply schema only");
            }
            let post = match db_service.id::<ChatListPost>(chat_reply_dto.post_id).await? {
                Some(post) if post.kind == u16::from(super::super::kind::KIND_CHAT_LIST_POST) => post,
                _ => return Err("no such post"),
            };
            if user_type == super::user::UserListId::USER_TYPE_STAFF && post.user_id != user_id {
                let mut found_invites: [std::mem::MaybeUninit<super::graph::GraphListLink>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
                let invited = db_service
                    .filter1000(super::super::kind::KIND_GRAPH_LIST_LINK, |link: &super::graph::GraphListLink| link.link_type == super::graph::GraphListLink::LINK_TYPE_CHAT_LIST_POST_RECIPIENT && link.a_id == post.id && link.b_id == user_id, &mut found_invites)
                    .await?;
                if invited == 0 {
                    return Err("staff may write only in their own or invited posts");
                }
            }
            let mut tmp_name_bytes = [0u8; 64];
            let mut unwritten = &mut tmp_name_bytes[..];
            std::io::Write::write_fmt(&mut unwritten, format_args!("chat-reply-{}-{}.part", user_id, chrono::Utc::now().timestamp_micros())).map_err(|_| "the tmp file name is longer than 64 bytes")?;
            let written = 64 - unwritten.len();
            let tmp_name = std::str::from_utf8(&tmp_name_bytes[..written]).map_err(|_| "the tmp file name is not utf-8")?;
            let tmp_path = std::env::temp_dir().join(tmp_name);
            let mut tmp = tokio::fs::OpenOptions::new().write(true).create_new(true).open(&tmp_path).await.map_err(|error| {
                tracing::Span::current().record("message", tracing::field::display(&error));
                "the message's tmp file could not be created"
            })?;
            let copied = tokio::io::copy(&mut tokio::io::AsyncReadExt::take(reader, MAX_MESSAGE_BYTES + 1), &mut tmp).await.map_err(|error| {
                tracing::Span::current().record("message", tracing::field::display(&error));
                "the message's tmp file could not be written"
            });
            drop(tmp);
            let read = tokio::fs::read(&tmp_path).await.map_err(|error| {
                tracing::Span::current().record("message", tracing::field::display(&error));
                "the message's tmp file could not be read"
            });
            tokio::fs::remove_file(&tmp_path).await.map_err(|error| {
                tracing::Span::current().record("message", tracing::field::display(&error));
                "the message's tmp file could not be removed"
            })?;
            if copied? > MAX_MESSAGE_BYTES {
                return Err("a chat message is longer than 65,536 bytes");
            }
            let message = read?;
            let message = std::str::from_utf8(&message).map_err(|_| "a chat message is not utf-8")?;
            let fields = message.strip_suffix('\u{1e}').ok_or("a chat message does not end with U+001E")?;
            if fields.contains('\u{1e}') || fields.contains('\0') {
                return Err("a chat message holds U+001E or a zero byte inside it");
            }
            if fields.split('\u{1f}').count() != 13 {
                return Err("a chat message is not 13 fields: text, 10 photos, reaction and quote");
            }
            for (index, field) in fields.split('\u{1f}').enumerate() {
                match index {
                    1..=10 => {
                        field.parse::<u64>().map_err(|_| "a photo of a chat message is not an asset id")?;
                    }
                    12 => {
                        field.parse::<u64>().map_err(|_| "the quote of a chat message is not a comment's time")?;
                    }
                    _ => {}
                }
            }
            let comment = [chrono::Utc::now().timestamp_millis().to_string().as_str(), "\u{1f}", message].concat();
            let mut found_replies: [std::mem::MaybeUninit<ChatListReply>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let reply_count = db_service.filter1000(super::super::kind::KIND_CHAT_LIST_REPLY, |reply: &ChatListReply| reply.post_id == post.id && reply.user_id == user_id, &mut found_replies).await?;
            match reply_count {
                0 => {
                    let file = AssetListFile::handle_post_list_file(db_service, media_dir, user_id, AssetListFile::ASSET_TYPE_TEXT, AssetListFile::MIME_TEXT_PLAIN, comment.as_bytes()).await?;
                    let mut reply: ChatListReply = unsafe { std::mem::zeroed() };
                    reply.post_id = post.id;
                    reply.user_id = user_id;
                    reply.asset_id = file.id;
                    ChatListReply::handle_post_list_reply(db_service, user_id, user_type, reply).await?;
                }
                1 => {
                    let reply = unsafe { found_replies[0].assume_init() };
                    let file = match db_service.id::<AssetListFile>(reply.asset_id).await? {
                        Some(file) if file.kind == u16::from(super::super::kind::KIND_ASSET_LIST_FILE) && file.asset_type == AssetListFile::ASSET_TYPE_TEXT && file.user_id == user_id => file,
                        _ => return Err("the writer's reply is not their text file"),
                    };
                    let mut file_name_bytes = [0u8; 24];
                    let file_name = file.file_name(&mut file_name_bytes)?;
                    tracing::Span::current().record("file", file_name);
                    let mut handle = tokio::fs::OpenOptions::new().append(true).open(std::path::Path::new(media_dir).join(file_name)).await.map_err(|error| {
                        tracing::Span::current().record("message", tracing::field::display(&error));
                        "the reply file could not be opened"
                    })?;
                    tokio::io::AsyncWriteExt::write_all(&mut handle, comment.as_bytes()).await.map_err(|error| {
                        tracing::Span::current().record("message", tracing::field::display(&error));
                        "the reply file could not be written"
                    })?;
                }
                _ => return Err("the writer has more than one reply on this post"),
            }
            Ok(comment)
        }
    }

    /// the `file` part, three lines in any order, each ending with 0x1e
    /// ```
    /// pub struct ChatListPostFilterFile<'a> {
    ///     pub started_by: &'a str,   // "started_by" 0x1f <user id> 0x1f <user id> … 0x1e; up to 1,000 ids as decimal text; no id means anyone
    ///     pub replied_by: &'a str,   // "replied_by" 0x1f <user id> 0x1f <user id> … 0x1e; up to 1,000 ids as decimal text; no id means anyone
    ///     pub time: &'a str,         // "time" 0x1f any|last_hour|today|this_week|older 0x1e
    /// }
    /// ```
    /// the answer
    /// ```
    /// pub struct ChatListPostFilterAnswer<'a> {
    ///     pub post_ids: &'a str,   // <post id> , <post id> …; the matching posts the caller may see, as decimal text, a comma between two ids, none after the last; empty when none matches
    /// }
    /// ```
    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct ChatListPostFilterDto {
        _pad: [u8; 64],
    }

    impl ChatListPostFilterDto {
        pub const MAX_IDS: usize = 1000;

        #[tracing::instrument(
            skip_all,
            fields(
                user = tracing::field::Empty,
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_list_post_filter(
            State(state): State<AppState>,
            TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
            mut multipart: axum::extract::Multipart,
        ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
            let span = tracing::Span::current();
            let user_list_id = state.require(bearer.token(), &span, super::user::UserListId::MASK_USER_TYPE_MANAGEMENT | super::user::UserListId::MASK_USER_TYPE_STAFF, "only management and staff may filter posts").await?;
            let mut sent = None;
            while let Ok(Some(field)) = multipart.next_field().await {
                if field.name() == Some("file") {
                    let chat_list_post_filter_dto = match sent {
                        Some(chat_list_post_filter_dto) => chat_list_post_filter_dto,
                        None => {
                            span.record("status", 400).record("message", "no 'dto' field before the 'file' field");
                            return Err((StatusCode::BAD_REQUEST, "no 'dto' field before the 'file' field"));
                        }
                    };
                    let text = field.bytes().await.map_err(|error| {
                        span.record("status", 400).record("message", tracing::field::display(&error));
                        (StatusCode::BAD_REQUEST, "the 'file' part could not be read")
                    })?;
                    let answer = Self::handle_list_post_filter(state.database.as_ref(), user_list_id.id, user_list_id.user_type, chat_list_post_filter_dto, &text).await.map_err(|error| {
                        span.record("status", 422).record("message", error);
                        (StatusCode::UNPROCESSABLE_ENTITY, error)
                    })?;
                    span.record("status", 200);
                    return Ok(axum::response::Response::new(axum::body::Body::from(answer)));
                }
                if field.name() == Some("dto") {
                    let bytes = field.bytes().await.map_err(|error| {
                        span.record("status", 400).record("message", tracing::field::display(&error));
                        (StatusCode::BAD_REQUEST, "the 'dto' part could not be read")
                    })?;
                    if bytes.len() != std::mem::size_of::<ChatListPostFilterDto>() {
                        span.record("status", 400).record("message", tracing::field::display(format_args!("PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride, got {}", bytes.len())));
                        return Err((StatusCode::BAD_REQUEST, "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride"));
                    }
                    sent = Some(unsafe { std::ptr::read_unaligned(bytes.as_ptr() as *const ChatListPostFilterDto) });
                }
            }
            span.record("status", 400).record("message", "no 'file' field in the form");
            Err((StatusCode::BAD_REQUEST, "no 'file' field in the form"))
        }

        pub async fn handle_list_post_filter(
            db_service: &impl DbService,
            user_id: u64,
            user_type: u8,
            chat_list_post_filter_dto: ChatListPostFilterDto,
            text: &[u8],
        ) -> Result<Bytes, &'static str> {
            const MINUTE_MS: u64 = 60_000;
            let mut started = [0u64; Self::MAX_IDS];
            let mut started_count = 0;
            let mut replied = [0u64; Self::MAX_IDS];
            let mut replied_count = 0;
            let mut oldest_age_ms = 0u64;
            let mut youngest_age_ms = u64::MAX;
            let mut seen = [false; 3];
            let lines = text.strip_suffix(&[0x1e]).ok_or("the filter text does not end with U+001E")?;
            for line in lines.split(|byte| *byte == 0x1e) {
                let mut parts = line.split(|byte| *byte == 0x1f);
                let name = parts.next().ok_or("a filter line is empty")?;
                let (which, ids, count) = match name {
                    b"started_by" => (0, &mut started, &mut started_count),
                    b"replied_by" => (1, &mut replied, &mut replied_count),
                    b"time" => {
                        if seen[2] {
                            return Err("the filter text has two time lines");
                        }
                        seen[2] = true;
                        match (parts.next(), parts.next()) {
                            (Some(b"any"), None) => {}
                            (Some(b"last_hour"), None) => youngest_age_ms = 60 * MINUTE_MS,
                            (Some(b"today"), None) => youngest_age_ms = 1440 * MINUTE_MS,
                            (Some(b"this_week"), None) => youngest_age_ms = 10080 * MINUTE_MS,
                            (Some(b"older"), None) => oldest_age_ms = 10080 * MINUTE_MS,
                            _ => return Err("the time line is not any, last_hour, today, this_week or older"),
                        }
                        continue;
                    }
                    _ => return Err("a filter line is not started_by, replied_by or time"),
                };
                if seen[which] {
                    return Err("the filter text has a people line twice");
                }
                seen[which] = true;
                for part in parts {
                    if *count == Self::MAX_IDS {
                        return Err("a people line holds more than 1,000 ids");
                    }
                    ids[*count] = std::str::from_utf8(part).map_err(|_| "a user id is not text")?.parse::<u64>().map_err(|_| "a user id is not a number")?;
                    *count += 1;
                }
            }
            if seen != [true; 3] {
                return Err("the filter text needs a started_by, a replied_by and a time line");
            }
            let mut found_posts: [std::mem::MaybeUninit<ChatListPost>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let wanted: ChatListPost = unsafe { std::mem::zeroed() };
            let post_count = ChatListPost::handle_list_post(db_service, user_id, user_type, &wanted, 0, &mut found_posts).await?;
            if post_count == 1000 {
                return Err("a read of 1,000 posts is cut short");
            }
            let posts = unsafe { std::slice::from_raw_parts(found_posts.as_ptr() as *const ChatListPost, post_count) };
            let now = chrono::Utc::now().timestamp_millis() as u64;
            let mut kept = [false; 1000];
            for (slot, post) in posts.iter().enumerate() {
                let age = now.saturating_sub(post.timestamp);
                kept[slot] = (started_count == 0 || started[..started_count].contains(&post.user_id)) && age >= oldest_age_ms && age < youngest_age_ms;
            }
            let mut found_replies: [std::mem::MaybeUninit<ChatListReply>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let reply_count = match replied_count {
                0 => 0,
                _ => db_service.filter1000(super::super::kind::KIND_CHAT_LIST_REPLY, |reply: &ChatListReply| replied[..replied_count].contains(&reply.user_id) && posts.iter().zip(kept.iter()).any(|(post, kept)| *kept && post.id == reply.post_id && post.user_id != reply.user_id), &mut found_replies).await?,
            };
            if reply_count == 1000 {
                return Err("a read of 1,000 replies is cut short");
            }
            let replies = unsafe { std::slice::from_raw_parts(found_replies.as_ptr() as *const ChatListReply, reply_count) };
            let mut answer = [0u8; 21_000];
            let mut unwritten = &mut answer[..];
            let mut first = true;
            for (slot, post) in posts.iter().enumerate() {
                let passes = kept[slot] && (replied_count == 0 || replies.iter().any(|reply| reply.post_id == post.id));
                if passes {
                    std::io::Write::write_fmt(&mut unwritten, format_args!("{}{}", if first { "" } else { "," }, post.id)).map_err(|_| "the answer is longer than 21,000 bytes")?;
                    first = false;
                }
            }
            let written = 21_000 - unwritten.len();
            Ok(Bytes::copy_from_slice(&answer[..written]))
        }
    }
}

pub mod geo {
    use axum::body::Bytes;
    use axum::extract::State;
    use axum::http::StatusCode;
    use axum_extra::headers::authorization::Bearer;
    use axum_extra::headers::Authorization;
    use axum_extra::TypedHeader;

    use super::commands::serve::AppState;
    use super::db_service::DbService;
    use super::id_service::IdService;

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct GeoListGeo {
        pub id: u64,            // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,          // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6],   // Offset 10..16 (6 bytes - Header Total: 16B)
        pub lat: f64,           // Offset 16..24 (8 bytes)
        pub long: f64,          // Offset 24..32 (8 bytes)
        pub country: [u8; 2],   // Offset 32..34 (2 bytes)
        pub postcode: [u8; 10], // Offset 34..44 (10 bytes)
        _pad: [u8; 20],         // Offset 44..64 (20 bytes)
    }

    impl GeoListGeo {
        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;
        pub const OP_STARTS_WITH: u8 = 6;
        pub const OP_CONTAINS: u8 = 7;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_LAT: u32 = 1;
        pub const FIELD_LONG: u32 = 2;
        pub const FIELD_COUNTRY: u32 = 3;
        pub const FIELD_POSTCODE: u32 = 4;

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

        pub fn passes_text<const N: usize>(
            ops: u64,
            field: u32,
            actual: &[u8; N],
            wanted: &[u8; N],
        ) -> bool {
            let actual_len = match actual.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            let wanted_len = match wanted.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_STARTS_WITH => actual[..actual_len].starts_with(&wanted[..wanted_len]),
                Self::OP_CONTAINS => {
                    wanted_len == 0
                        || actual[..actual_len]
                            .windows(wanted_len)
                            .any(|window| window == &wanted[..wanted_len])
                }
                _ => false,
            }
        }

        pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
            Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
                && Self::passes(ops, Self::FIELD_LAT, self.lat, wanted.lat)
                && Self::passes(ops, Self::FIELD_LONG, self.long, wanted.long)
                && Self::passes_text(ops, Self::FIELD_COUNTRY, &self.country, &wanted.country)
                && Self::passes_text(ops, Self::FIELD_POSTCODE, &self.postcode, &wanted.postcode)
        }

        pub fn list_geo(&mut self) {}

        pub fn post_list_geo(&mut self) {}

        pub fn put_list_geo(&mut self) {}

        pub fn patch_list_geo_lat(&mut self) {}

        pub fn patch_list_geo_long(&mut self) {}

        pub fn patch_list_geo_country(&mut self) {}

        pub fn patch_list_geo_postcode(&mut self) {}
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct GeoListTracker {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        pub user_id: u64,     // Offset 16..24 (8 bytes)
        pub lat: f64,         // Offset 24..32 (8 bytes)
        pub long: f64,        // Offset 32..40 (8 bytes)
        pub timestamp: i64,   // Offset 40..48 (8 bytes)
        _pad: [u8; 16],       // Offset 48..64 (16 bytes)
    }

    impl GeoListTracker {
        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_USER_ID: u32 = 1;
        pub const FIELD_LAT: u32 = 2;
        pub const FIELD_LONG: u32 = 3;
        pub const FIELD_TIMESTAMP: u32 = 4;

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
                && Self::passes(ops, Self::FIELD_USER_ID, self.user_id, wanted.user_id)
                && Self::passes(ops, Self::FIELD_LAT, self.lat, wanted.lat)
                && Self::passes(ops, Self::FIELD_LONG, self.long, wanted.long)
                && Self::passes(ops, Self::FIELD_TIMESTAMP, self.timestamp, wanted.timestamp)
        }

        pub fn list_tracker(&mut self) {}

        pub fn post_list_tracker(&mut self) {}

        pub fn put_list_tracker(&mut self) {}

        pub fn patch_list_tracker_user_id(&mut self) {}

        pub fn patch_list_tracker_lat(&mut self) {}

        pub fn patch_list_tracker_long(&mut self) {}

        pub fn patch_list_tracker_timestamp(&mut self) {}

        #[tracing::instrument(
            skip_all,
            fields(
                user = tracing::field::Empty,
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_post_list_tracker(
            State(state): State<AppState>,
            TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
            body: Bytes,
        ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
            let span = tracing::Span::current();
            if body.len() != std::mem::size_of::<GeoListTracker>() {
                span.record("status", 400).record("message", tracing::field::display(format_args!("PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride, got {}", body.len())));
                return Err((StatusCode::BAD_REQUEST, "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride"));
            }
            let user_list_id = state.require(bearer.token(), &span, super::user::UserListId::MASK_USER_TYPE_MANAGEMENT | super::user::UserListId::MASK_USER_TYPE_STAFF, "only management and staff may create trackers").await?;
            let geo_list_tracker = Self::handle_post_list_tracker(state.database.as_ref(), user_list_id.id, unsafe { std::ptr::read_unaligned(body.as_ptr() as *const GeoListTracker) }).await.map_err(|error| {
                span.record("status", 500).record("message", error);
                (StatusCode::INTERNAL_SERVER_ERROR, error)
            })?;
            span.record("status", 200);
            Ok(axum::response::Response::new(axum::body::Body::from(unsafe { std::slice::from_raw_parts(&geo_list_tracker as *const GeoListTracker as *const u8, std::mem::size_of::<GeoListTracker>()) }.to_vec())))
        }

        pub async fn handle_post_list_tracker(
            db_service: &(impl DbService + IdService),
            user_id: u64,
            body: GeoListTracker,
        ) -> Result<GeoListTracker, &'static str> {
            let next_id = db_service.next_id().await;
            let mut geo_list_tracker = body;
            geo_list_tracker.id = next_id.id();
            geo_list_tracker.kind = u16::from(super::super::kind::KIND_GEO_LIST_TRACKER);
            geo_list_tracker.user_id = user_id;
            db_service.create_with_id(unsafe { std::slice::from_raw_parts((&geo_list_tracker as *const GeoListTracker) as *const u8, std::mem::size_of::<GeoListTracker>()) }).await?;
            next_id.commit();
            geo_list_tracker.post_list_tracker();
            Ok(geo_list_tracker)
        }
    }
}

pub mod asset {
    use super::commands::serve::AppState;
    use super::db_service::DbService;
    use super::id_service::IdService;
    use super::super::kind::KIND_ASSET_LIST_FILE;
    use axum::extract::{Multipart, State};
    use axum::http::StatusCode;
    use axum_extra::TypedHeader;
    use axum_extra::headers::Authorization;
    use axum_extra::headers::authorization::Bearer;
    use tokio::io::AsyncRead;

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct AssetListFile {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        pub user_id: u64,     // Offset 16..24 (8 bytes)
        pub asset_type: u8,   // Offset 24..25 (1 byte)
        pub mime: u8,         // Offset 25..26 (1 byte)
        pub permission: u8,   // Offset 26..27 (1 byte)
        _pad: [u8; 37],       // Offset 27..64 (37 bytes)
    }

    impl AssetListFile {
        pub const PERMISSION_OWNER: u8 = 0;
        pub const PERMISSION_STAFF: u8 = 1;
        pub const PERMISSION_PUBLIC: u8 = 2;
        pub const PERMISSION_PASSWORD: u8 = 3;

        pub const ASSET_TYPE_AUDIO: u8 = 0;
        pub const ASSET_TYPE_IMAGE: u8 = 1;
        pub const ASSET_TYPE_VIDEO: u8 = 2;
        pub const ASSET_TYPE_TEXT: u8 = 3;
        pub const ASSET_TYPE_APPLICATION: u8 = 4;

        pub const MIME_AUDIO_MP3: u8 = 0;
        pub const MIME_IMAGE_PNG: u8 = 1;
        pub const MIME_IMAGE_JPG: u8 = 2;
        pub const MIME_TEXT_PLAIN: u8 = 3;
        pub const MIME_APPLICATION_PDF: u8 = 4;
        pub const MIME_VIDEO_MP4: u8 = 5;
        pub const MIME_HCL: u8 = 6;
        pub const MIME_TEXT_HTML: u8 = 7;

        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_USER_ID: u32 = 1;
        pub const FIELD_ASSET_TYPE: u32 = 2;
        pub const FIELD_MIME: u32 = 3;
        pub const FIELD_PERMISSION: u32 = 4;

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
                && Self::passes(ops, Self::FIELD_USER_ID, self.user_id, wanted.user_id)
                && Self::passes(
                    ops,
                    Self::FIELD_ASSET_TYPE,
                    self.asset_type,
                    wanted.asset_type,
                )
                && Self::passes(ops, Self::FIELD_MIME, self.mime, wanted.mime)
                && Self::passes(ops, Self::FIELD_PERMISSION, self.permission, wanted.permission)
        }

        pub fn file_name<'a>(&self, bytes: &'a mut [u8; 24]) -> Result<&'a str, &'static str> {
            let ext = match self.mime {
                Self::MIME_AUDIO_MP3 => "mp3",
                Self::MIME_IMAGE_PNG => "png",
                Self::MIME_IMAGE_JPG => "jpg",
                Self::MIME_TEXT_PLAIN => "txt",
                Self::MIME_APPLICATION_PDF => "pdf",
                Self::MIME_VIDEO_MP4 => "mp4",
                Self::MIME_HCL => "hcl",
                Self::MIME_TEXT_HTML => "html",
                _ => return Err("the file's mime is not known"),
            };
            let mut unwritten = &mut bytes[..];
            std::io::Write::write_fmt(&mut unwritten, format_args!("{}.{}", self.id, ext)).map_err(|_| "the file name is longer than 24 bytes")?;
            let written = 24 - unwritten.len();
            std::str::from_utf8(&bytes[..written]).map_err(|_| "the file name is not utf-8")
        }

        pub fn list_file(&mut self) {}

        #[tracing::instrument(
            skip_all,
            fields(
                user = tracing::field::Empty,
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_list_file(
            State(state): State<AppState>,
            headers: axum::http::HeaderMap,
        ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
            use axum_extra::headers::HeaderMapExt;
            let span = tracing::Span::current();
            let bearer = headers.typed_get::<Authorization<Bearer>>();
            let mut wanted: AssetListFile = unsafe { std::mem::zeroed() };
            if let Some(filter) = headers.get("filter") {
                hex::decode_to_slice(filter.as_bytes(), unsafe { std::slice::from_raw_parts_mut(&mut wanted as *mut AssetListFile as *mut u8, std::mem::size_of::<AssetListFile>()) }).map_err(|error| {
                    span.record("status", 400).record("message", tracing::field::display(&error));
                    (StatusCode::BAD_REQUEST, "FILTER_NOT_HEX")
                })?;
            }
            let ops: u64 = unsafe { std::ptr::read_unaligned((&wanted as *const AssetListFile as *const u8).add(8) as *const u64) };
            let mut found: [std::mem::MaybeUninit<AssetListFile>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let count = match bearer {
                Some(Authorization(bearer)) => {
                    let user_list_id = state.require(bearer.token(), &span, super::user::UserListId::MASK_USER_TYPE_MANAGEMENT | super::user::UserListId::MASK_USER_TYPE_STAFF, "only management and staff may list files").await?;
                    Self::handle_list_file(state.database.as_ref(), user_list_id.id, user_list_id.user_type, &wanted, ops, &mut found).await
                }
                None => state.database.filter1000(KIND_ASSET_LIST_FILE, |file: &AssetListFile| file.permission == AssetListFile::PERMISSION_PUBLIC && file.passes_filter(&wanted, ops), &mut found).await,
            }
            .map_err(|error| {
                span.record("status", 500).record("message", error);
                (StatusCode::INTERNAL_SERVER_ERROR, error)
            })?;
            span.record("status", 200);
            Ok(axum::response::Response::new(axum::body::Body::from(unsafe { std::slice::from_raw_parts(found.as_ptr() as *const u8, count * std::mem::size_of::<AssetListFile>()) }.to_vec())))
        }

        pub async fn handle_list_file(
            db_service: &impl DbService,
            user_id: u64,
            user_type: u8,
            wanted: &AssetListFile,
            ops: u64,
            found: &mut [std::mem::MaybeUninit<AssetListFile>; 1000],
        ) -> Result<usize, &'static str> {
            let mut found_can_read: [std::mem::MaybeUninit<super::graph::GraphListLink>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let can_read_count = match user_type {
                super::user::UserListId::USER_TYPE_STAFF => db_service.filter1000(super::super::kind::KIND_GRAPH_LIST_LINK, |link: &super::graph::GraphListLink| link.link_type == super::graph::GraphListLink::LINK_TYPE_ASSET_CAN_READ && link.b_id == user_id, &mut found_can_read).await?,
                _ => 0,
            };
            if can_read_count == 1000 {
                return Err("a read of 1,000 read links is cut short");
            }
            let can_read = unsafe { std::slice::from_raw_parts(found_can_read.as_ptr() as *const super::graph::GraphListLink, can_read_count) };
            let count = db_service
                .filter1000(
                    KIND_ASSET_LIST_FILE,
                    |file: &AssetListFile| file.passes_filter(wanted, ops) && (user_type != super::user::UserListId::USER_TYPE_STAFF || file.permission != AssetListFile::PERMISSION_OWNER || file.user_id == user_id || can_read.iter().any(|link| link.a_id == file.id)),
                    found,
                )
                .await?;
            found[..count].iter_mut().for_each(|file| unsafe { file.assume_init_mut() }.list_file());
            Ok(count)
        }

        pub fn post_list_file(&mut self) {}

        #[tracing::instrument(
            skip_all,
            fields(
                user = tracing::field::Empty,
                file = tracing::field::Empty,
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_post_list_file(
            State(state): State<AppState>,
            TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
            mut multipart: Multipart,
        ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
            use futures::TryStreamExt;
            use tokio::io::AsyncReadExt;
            let span = tracing::Span::current();
            let user_list_id = state.require(bearer.token(), &span, super::user::UserListId::MASK_USER_TYPE_STAFF | super::user::UserListId::MASK_USER_TYPE_MANAGEMENT, "only staff and management may create files").await?;
            let mut sent_password = None;
            while let Ok(Some(field)) = multipart.next_field().await {
                if field.name() == Some("file") {
                    let mut reader = tokio_util::io::StreamReader::new(field.map_err(std::io::Error::other));
                    let mut head = Vec::new();
                    (&mut reader).take(8192).read_to_end(&mut head).await.map_err(|error| {
                        span.record("status", 400).record("message", tracing::field::display(&error));
                        (StatusCode::BAD_REQUEST, "the 'file' part could not be read")
                    })?;
                    let (asset_type, mime) = match infer::get(&head).map(|kind| kind.mime_type()) {
                        Some("audio/mpeg") => (AssetListFile::ASSET_TYPE_AUDIO, AssetListFile::MIME_AUDIO_MP3),
                        Some("image/png") => (AssetListFile::ASSET_TYPE_IMAGE, AssetListFile::MIME_IMAGE_PNG),
                        Some("image/jpeg") => (AssetListFile::ASSET_TYPE_IMAGE, AssetListFile::MIME_IMAGE_JPG),
                        Some("application/pdf") => (AssetListFile::ASSET_TYPE_APPLICATION, AssetListFile::MIME_APPLICATION_PDF),
                        Some("text/html") => (AssetListFile::ASSET_TYPE_TEXT, AssetListFile::MIME_TEXT_HTML),
                        None if std::str::from_utf8(&head).err().is_none_or(|error| error.error_len().is_none()) => (AssetListFile::ASSET_TYPE_TEXT, AssetListFile::MIME_TEXT_PLAIN),
                        _ => {
                            span.record("status", 400).record("message", "the file is not mp3, png, jpg, pdf or text");
                            return Err((StatusCode::BAD_REQUEST, "the file is not mp3, png, jpg, pdf or text"));
                        }
                    };
                    let mut asset = Self::handle_post_list_file(state.database.as_ref(), &state.media_dir, user_list_id.id, asset_type, mime, head.as_slice().chain(reader))
                        .await
                        .map_err(|error| {
                            span.record("status", 500).record("message", error);
                            (StatusCode::INTERNAL_SERVER_ERROR, error)
                        })?;
                    if let Some(password) = sent_password {
                        let mut password_path = [0u8; 1024];
                        let mut unwritten = &mut password_path[..];
                        std::io::Write::write_fmt(&mut unwritten, format_args!("{}/{}-password.txt", state.media_dir, asset.id)).map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "the password file path is longer than 1,024 bytes"))?;
                        let written = 1024 - unwritten.len();
                        let password_file = std::str::from_utf8(&password_path[..written]).map_err(|_| (StatusCode::INTERNAL_SERVER_ERROR, "the password file path is not utf-8"))?;
                        tokio::fs::write(password_file, &password).await.map_err(|error| {
                            span.record("status", 500).record("message", tracing::field::display(&error));
                            (StatusCode::INTERNAL_SERVER_ERROR, "the password file could not be written")
                        })?;
                        asset.permission = AssetListFile::PERMISSION_PASSWORD;
                        state.database.update_with_id(asset.id, unsafe { std::slice::from_raw_parts(&asset as *const AssetListFile as *const u8, 64) }).await.map_err(|error| {
                            span.record("status", 500).record("message", error);
                            (StatusCode::INTERNAL_SERVER_ERROR, error)
                        })?;
                    }
                    span.record("status", 200);
                    let bytes = unsafe { std::slice::from_raw_parts(&asset as *const AssetListFile as *const u8, 64) };
                    return Ok(axum::response::Response::new(axum::body::Body::from(bytes.to_vec())));
                }
                if field.name() == Some("password") {
                    let password = field.bytes().await.map_err(|error| {
                        span.record("status", 400).record("message", tracing::field::display(&error));
                        (StatusCode::BAD_REQUEST, "the 'password' part could not be read")
                    })?;
                    if password.is_empty() || password.len() > 256 {
                        span.record("status", 400).record("message", "the password is not 1 to 256 bytes");
                        return Err((StatusCode::BAD_REQUEST, "the password is not 1 to 256 bytes"));
                    }
                    sent_password = Some(password);
                }
            }
            span.record("status", 400).record("message", "no 'file' field in the form");
            Err((StatusCode::BAD_REQUEST, "no 'file' field in the form"))
        }

        pub async fn handle_post_list_file(
            db_service: &(impl DbService + IdService),
            media_dir: &str,
            user_id: u64,
            asset_type: u8,
            mime: u8,
            mut reader: impl AsyncRead + Unpin,
        ) -> Result<AssetListFile, &'static str> {
            let next_id = db_service.next_id().await;
            let mut asset: AssetListFile = unsafe { std::mem::zeroed() };
            asset.id = next_id.id();
            asset.kind = u16::from(KIND_ASSET_LIST_FILE);
            asset.user_id = user_id;
            asset.asset_type = asset_type;
            asset.mime = mime;
            let mut file_name_bytes = [0u8; 24];
            let file_name = asset.file_name(&mut file_name_bytes)?;
            tracing::Span::current().record("file", file_name);

            let mut file = tokio::fs::File::create(std::path::Path::new(media_dir).join(file_name)).await.map_err(|error| {
                tracing::Span::current().record("message", tracing::field::display(&error));
                "asset file could not be created"
            })?;
            tokio::io::copy(&mut reader, &mut file).await.map_err(|error| {
                tracing::Span::current().record("message", tracing::field::display(&error));
                "asset file could not be written"
            })?;

            db_service
                .create_with_id(unsafe {
                    std::slice::from_raw_parts(
                        (&asset as *const AssetListFile) as *const u8,
                        64,
                    )
                })
                .await?;
            next_id.commit();
            asset.post_list_file();
            Ok(asset)
        }

        #[tracing::instrument(
            skip_all,
            fields(
                user = tracing::field::Empty,
                file = tracing::field::Empty,
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_put_list_file(
            State(state): State<AppState>,
            TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
            mut multipart: Multipart,
        ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
            use futures::TryStreamExt;
            use tokio::io::AsyncReadExt;
            let span = tracing::Span::current();
            let user_list_id = state.require(bearer.token(), &span, super::user::UserListId::MASK_USER_TYPE_STAFF | super::user::UserListId::MASK_USER_TYPE_MANAGEMENT, "only staff and management may change files").await?;
            let mut sent_id = None;
            while let Ok(Some(field)) = multipart.next_field().await {
                if field.name() == Some("file") {
                    let id = match sent_id {
                        Some(id) => id,
                        None => {
                            span.record("status", 400).record("message", "no 'id' field before the 'file' field");
                            return Err((StatusCode::BAD_REQUEST, "no 'id' field before the 'file' field"));
                        }
                    };
                    let mut reader = tokio_util::io::StreamReader::new(field.map_err(std::io::Error::other));
                    let mut head = Vec::new();
                    (&mut reader).take(8192).read_to_end(&mut head).await.map_err(|error| {
                        span.record("status", 400).record("message", tracing::field::display(&error));
                        (StatusCode::BAD_REQUEST, "the 'file' part could not be read")
                    })?;
                    let (asset_type, mime) = match infer::get(&head).map(|kind| kind.mime_type()) {
                        Some("audio/mpeg") => (AssetListFile::ASSET_TYPE_AUDIO, AssetListFile::MIME_AUDIO_MP3),
                        Some("image/png") => (AssetListFile::ASSET_TYPE_IMAGE, AssetListFile::MIME_IMAGE_PNG),
                        Some("image/jpeg") => (AssetListFile::ASSET_TYPE_IMAGE, AssetListFile::MIME_IMAGE_JPG),
                        Some("application/pdf") => (AssetListFile::ASSET_TYPE_APPLICATION, AssetListFile::MIME_APPLICATION_PDF),
                        Some("text/html") => (AssetListFile::ASSET_TYPE_TEXT, AssetListFile::MIME_TEXT_HTML),
                        None if std::str::from_utf8(&head).err().is_none_or(|error| error.error_len().is_none()) => (AssetListFile::ASSET_TYPE_TEXT, AssetListFile::MIME_TEXT_PLAIN),
                        _ => {
                            span.record("status", 400).record("message", "the file is not mp3, png, jpg, pdf or text");
                            return Err((StatusCode::BAD_REQUEST, "the file is not mp3, png, jpg, pdf or text"));
                        }
                    };
                    Self::handle_put_list_file(state.database.as_ref(), &state.media_dir, user_list_id.id, id, asset_type, mime, head.as_slice().chain(reader))
                        .await
                        .map_err(|error| {
                            span.record("status", 500).record("message", error);
                            (StatusCode::INTERNAL_SERVER_ERROR, error)
                        })?;
                    span.record("status", 200);
                    return Ok(axum::response::Response::new(axum::body::Body::empty()));
                }
                if field.name() == Some("id") {
                    let text = field.text().await.map_err(|error| {
                        span.record("status", 400).record("message", tracing::field::display(&error));
                        (StatusCode::BAD_REQUEST, "the 'id' part could not be read")
                    })?;
                    sent_id = Some(text.parse::<u64>().map_err(|error| {
                        span.record("status", 400).record("message", tracing::field::display(&error));
                        (StatusCode::BAD_REQUEST, "the 'id' part is not a number")
                    })?);
                }
            }
            span.record("status", 400).record("message", "no 'file' field in the form");
            Err((StatusCode::BAD_REQUEST, "no 'file' field in the form"))
        }

        pub async fn handle_put_list_file(
            db_service: &impl DbService,
            media_dir: &str,
            user_id: u64,
            id: u64,
            asset_type: u8,
            mime: u8,
            mut reader: impl AsyncRead + Unpin,
        ) -> Result<(), &'static str> {
            let asset = match db_service.id::<AssetListFile>(id).await? {
                Some(asset) if asset.kind == u16::from(KIND_ASSET_LIST_FILE) && asset.user_id == user_id => asset,
                _ => return Err("no file of this user"),
            };
            if asset.asset_type != asset_type || asset.mime != mime {
                return Err("the new file is not of the stored file's type");
            }
            let mut file_name_bytes = [0u8; 24];
            let file_name = asset.file_name(&mut file_name_bytes)?;
            tracing::Span::current().record("file", file_name);

            let path = std::path::Path::new(media_dir).join(file_name);
            let part = path.with_extension("part");
            let mut file = tokio::fs::File::create(&part).await.map_err(|error| {
                tracing::Span::current().record("message", tracing::field::display(&error));
                "asset file could not be created"
            })?;
            tokio::io::copy(&mut reader, &mut file).await.map_err(|error| {
                tracing::Span::current().record("message", tracing::field::display(&error));
                "asset file could not be written"
            })?;
            tokio::fs::rename(&part, &path).await.map_err(|error| {
                tracing::Span::current().record("message", tracing::field::display(&error));
                "asset file could not be replaced"
            })
        }

        pub fn put_list_file(&mut self) {}

        pub fn patch_list_file_user_id(&mut self) {}

        pub fn patch_list_file_asset_type(&mut self) {}

        pub fn patch_list_file_mime(&mut self) {}

        pub fn patch_list_file_permission(&mut self) {}
    }
}

pub mod music {
    use axum::body::Bytes;
    use axum::extract::State;
    use axum::http::StatusCode;
    use axum_extra::TypedHeader;
    use axum_extra::headers::Authorization;
    use axum_extra::headers::authorization::Bearer;

    use super::commands::serve::AppState;
    use super::db_service::DbService;

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct MusicListLine {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        /// lyrics
        pub asset_id: u64,    // Offset 16..24 (8 bytes)
        _pad: [u8; 40],       // Offset 24..64 (40 bytes)
    }

    impl MusicListLine {
        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_ASSET_ID: u32 = 1;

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
                && Self::passes(ops, Self::FIELD_ASSET_ID, self.asset_id, wanted.asset_id)
        }

        pub fn list_line(&mut self) {}

        pub fn post_list_line(&mut self) {}

        pub fn put_list_line(&mut self) {}

        pub fn patch_list_line_asset_id(&mut self) {}
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct MusicListPart {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        pub line_id: u64,     // Offset 16..24 (8 bytes)
        pub word_id: u64,     // Offset 24..32 (8 bytes)
        /// https://gemini.google.com/share/d/1TpFryuqhFQoy6eHAh9aqWTCg-VXNS-na?usp=sharing
        pub sort: u64,        // Offset 32..40 (8 bytes)
        /// seconds
        pub start: f64,       // Offset 40..48 (8 bytes)
        /// seconds
        pub end: f64,         // Offset 48..56 (8 bytes)
        _pad: [u8; 8],        // Offset 56..64 (8 bytes)
    }

    impl MusicListPart {
        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_LINE_ID: u32 = 1;
        pub const FIELD_WORD_ID: u32 = 2;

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
                && Self::passes(ops, Self::FIELD_LINE_ID, self.line_id, wanted.line_id)
                && Self::passes(ops, Self::FIELD_WORD_ID, self.word_id, wanted.word_id)
        }

        pub fn list_part(&mut self) {}

        pub fn post_list_part(&mut self) {}

        pub fn put_list_part(&mut self) {}

        pub fn patch_list_part_line_id(&mut self) {}

        pub fn patch_list_part_word_id(&mut self) {}
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct MusicListAnnotation {
        pub id: u64,             // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,           // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6],    // Offset 10..16 (6 bytes - Header Total: 16B)
        pub line_id: u64,        // Offset 16..24 (8 bytes)
        pub annotation_type: u8, // Offset 24..25 (1 byte)
        pub value: [u8; 39],     // Offset 25..64 (39 bytes)
    }

    impl MusicListAnnotation {
        pub const ANNOTATION_TYPE_MEANING: u8 = 0;
        pub const ANNOTATION_TYPE_GOAL: u8 = 1;

        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;
        pub const OP_STARTS_WITH: u8 = 6;
        pub const OP_CONTAINS: u8 = 7;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_LINE_ID: u32 = 1;
        pub const FIELD_ANNOTATION_TYPE: u32 = 2;
        pub const FIELD_VALUE: u32 = 3;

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

        pub fn passes_text<const N: usize>(
            ops: u64,
            field: u32,
            actual: &[u8; N],
            wanted: &[u8; N],
        ) -> bool {
            let actual_len = match actual.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            let wanted_len = match wanted.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_STARTS_WITH => actual[..actual_len].starts_with(&wanted[..wanted_len]),
                Self::OP_CONTAINS => {
                    wanted_len == 0
                        || actual[..actual_len]
                            .windows(wanted_len)
                            .any(|window| window == &wanted[..wanted_len])
                }
                _ => false,
            }
        }

        pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
            Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
                && Self::passes(ops, Self::FIELD_LINE_ID, self.line_id, wanted.line_id)
                && Self::passes(
                    ops,
                    Self::FIELD_ANNOTATION_TYPE,
                    self.annotation_type,
                    wanted.annotation_type,
                )
                && Self::passes_text(ops, Self::FIELD_VALUE, &self.value, &wanted.value)
        }

        pub fn list_annotation(&mut self) {}

        pub fn post_list_annotation(&mut self) {}

        pub fn put_list_annotation(&mut self) {}

        pub fn patch_list_annotation_line_id(&mut self) {}

        pub fn patch_list_annotation_annotation_type(&mut self) {}

        pub fn patch_list_annotation_value(&mut self) {}
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct MusicListGenre {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        pub value: [u8; 32],  // Offset 16..48 (32 bytes)
        _pad: [u8; 16],       // Offset 48..64 (16 bytes)
    }

    impl MusicListGenre {
        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;
        pub const OP_STARTS_WITH: u8 = 6;
        pub const OP_CONTAINS: u8 = 7;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_VALUE: u32 = 1;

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

        pub fn passes_text<const N: usize>(
            ops: u64,
            field: u32,
            actual: &[u8; N],
            wanted: &[u8; N],
        ) -> bool {
            let actual_len = match actual.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            let wanted_len = match wanted.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_STARTS_WITH => actual[..actual_len].starts_with(&wanted[..wanted_len]),
                Self::OP_CONTAINS => {
                    wanted_len == 0
                        || actual[..actual_len]
                            .windows(wanted_len)
                            .any(|window| window == &wanted[..wanted_len])
                }
                _ => false,
            }
        }

        pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
            Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
                && Self::passes_text(ops, Self::FIELD_VALUE, &self.value, &wanted.value)
        }

        pub fn list_genre(&mut self) {}

        pub fn post_list_genre(&mut self) {}

        pub fn put_list_genre(&mut self) {}

        pub fn patch_list_genre_value(&mut self) {}
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct MusicExtractAssetDto {
        pub asset_id: u64,    // Offset 0..8   (8 bytes)
        pub extract_type: u8, // Offset 8..9   (1 byte)
        _pad: [u8; 55],       // Offset 9..64  (55 bytes)
    }

    impl MusicExtractAssetDto {
        pub const EXTRACT_TYPE_IMAGE: u8 = 0;
        pub const EXTRACT_TYPE_GENRE: u8 = 1;
        pub const EXTRACT_TYPE_LYRICS: u8 = 2;

        pub const HEADER_SYLT: u8 = 0x01;
        pub const HEADER_USLT: u8 = 0x02;

        pub const SEPARATOR_LINE: u8 = 0x1D;
        pub const SEPARATOR_WORD: u8 = 0x1E;
        pub const SEPARATOR_PART: u8 = 0x1F;

        pub const LAST_END_MS: u32 = 5_000;

        #[tracing::instrument(
            skip_all,
            fields(
                user = tracing::field::Empty,
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_extract_asset(
            State(state): State<AppState>,
            TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
            body: Bytes,
        ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
            let span = tracing::Span::current();
            if body.len() != 64 {
                span.record("status", 400).record("message", tracing::field::display(format_args!("PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride, got {}", body.len())));
                return Err((StatusCode::BAD_REQUEST, "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride"));
            }
            let music_extract_asset_dto: MusicExtractAssetDto = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const MusicExtractAssetDto) };
            state.require(bearer.token(), &span, super::user::UserListId::MASK_USER_TYPE_MANAGEMENT, "only management may extract assets").await?;
            let extracted = Self::handle_extract_asset(state.database.as_ref(), &state.media_dir, music_extract_asset_dto)
                .await
                .map_err(|error| {
                    span.record("status", 500).record("message", error);
                    (StatusCode::INTERNAL_SERVER_ERROR, error)
                })?;
            let content_type = match music_extract_asset_dto.extract_type {
                MusicExtractAssetDto::EXTRACT_TYPE_IMAGE => match infer::get(&extracted) {
                    Some(kind) => kind.mime_type(),
                    None => {
                        span.record("status", 500).record("message", "cover picture type inference failed");
                        return Err((StatusCode::INTERNAL_SERVER_ERROR, "cover picture type inference failed"));
                    }
                },
                _ => "text/plain; charset=utf-8",
            };
            span.record("status", 200);
            let mut response = axum::response::Response::new(axum::body::Body::from(extracted));
            response.headers_mut().insert(axum::http::header::CONTENT_TYPE, axum::http::HeaderValue::from_static(content_type));
            Ok(response)
        }

        pub async fn handle_extract_asset(
            db_service: &impl DbService,
            media_dir: &str,
            music_extract_asset_dto: MusicExtractAssetDto,
        ) -> Result<Vec<u8>, &'static str> {
            super::commands::extract_asset::command(db_service, media_dir, music_extract_asset_dto.asset_id, music_extract_asset_dto.extract_type).await
        }
    }
}

pub mod graph {
    use axum::body::Bytes;
    use axum::extract::State;
    use axum::http::StatusCode;
    use axum_extra::headers::authorization::Bearer;
    use axum_extra::headers::Authorization;
    use axum_extra::TypedHeader;

    use super::asset::AssetListFile;
    use super::commands::serve::AppState;
    use super::db_service::DbService;
    use super::id_service::IdService;

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct GraphListLink {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        pub a_id: u64,        // Offset 16..24 (8 bytes)
        pub b_id: u64,        // Offset 24..32 (8 bytes)
        pub link_type: u8,    // Offset 32..33 (1 byte)
        _pad: [u8; 31],       // Offset 33..64 (31 bytes)link_ty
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

        #[tracing::instrument(
            skip_all,
            fields(
                user = tracing::field::Empty,
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_list_link(
            State(state): State<AppState>,
            TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
            headers: axum::http::HeaderMap,
        ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
            let span = tracing::Span::current();
            let mut wanted: GraphListLink = unsafe { std::mem::zeroed() };
            if let Some(filter) = headers.get("filter") {
                if filter.len() != 128 {
                    span.record("status", 400).record("message", tracing::field::display(format_args!("{} got {}", "FILTER_SIZE_MISMATCH: Expected exact 128 hex characters", filter.len())));
                    return Err((StatusCode::BAD_REQUEST, "FILTER_SIZE_MISMATCH: Expected exact 128 hex characters"));
                }
                hex::decode_to_slice(filter.as_bytes(), unsafe { std::slice::from_raw_parts_mut(&mut wanted as *mut GraphListLink as *mut u8, std::mem::size_of::<GraphListLink>()) }).map_err(|error| {
                    span.record("status", 400).record("message", tracing::field::display(&error));
                    (StatusCode::BAD_REQUEST, "FILTER_NOT_HEX")
                })?;
            }
            let ops: u64 = unsafe { std::ptr::read_unaligned((&wanted as *const GraphListLink as *const u8).add(8) as *const u64) };
            let user_list_id = state.require(bearer.token(), &span, super::user::UserListId::MASK_USER_TYPE_MANAGEMENT | super::user::UserListId::MASK_USER_TYPE_STAFF, "only management and staff may list links").await?;
            let mut found: [std::mem::MaybeUninit<GraphListLink>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let count = Self::handle_list_link(state.database.as_ref(), user_list_id.id, user_list_id.user_type, &wanted, ops, &mut found).await.map_err(|error| {
                span.record("status", 500).record("message", error);
                (StatusCode::INTERNAL_SERVER_ERROR, error)
            })?;
            span.record("status", 200);
            Ok(axum::response::Response::new(axum::body::Body::from(unsafe { std::slice::from_raw_parts(found.as_ptr() as *const u8, count * std::mem::size_of::<GraphListLink>()) }.to_vec())))
        }

        pub async fn handle_list_link(
            db_service: &impl DbService,
            user_id: u64,
            user_type: u8,
            wanted: &GraphListLink,
            ops: u64,
            found: &mut [std::mem::MaybeUninit<GraphListLink>; 1000],
        ) -> Result<usize, &'static str> {
            let mut found_invites: [std::mem::MaybeUninit<GraphListLink>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let invite_count = match user_type {
                super::user::UserListId::USER_TYPE_STAFF => db_service.filter1000(super::super::kind::KIND_GRAPH_LIST_LINK, |link: &GraphListLink| link.link_type == Self::LINK_TYPE_CHAT_LIST_POST_RECIPIENT && link.b_id == user_id, &mut found_invites).await?,
                _ => 0,
            };
            if invite_count == 1000 {
                return Err("a read of 1,000 invites is cut short");
            }
            let invites = unsafe { std::slice::from_raw_parts(found_invites.as_ptr() as *const GraphListLink, invite_count) };
            let mut found_posts: [std::mem::MaybeUninit<super::chat::ChatListPost>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let post_count = match user_type {
                super::user::UserListId::USER_TYPE_STAFF => db_service.filter1000(super::super::kind::KIND_CHAT_LIST_POST, |post: &super::chat::ChatListPost| post.user_id == user_id, &mut found_posts).await?,
                _ => 0,
            };
            if post_count == 1000 {
                return Err("a read of 1,000 own posts is cut short");
            }
            let posts = unsafe { std::slice::from_raw_parts(found_posts.as_ptr() as *const super::chat::ChatListPost, post_count) };
            let count = db_service
                .filter1000(
                    super::super::kind::KIND_GRAPH_LIST_LINK,
                    |link: &GraphListLink| link.passes_filter(wanted, ops) && (user_type != super::user::UserListId::USER_TYPE_STAFF || link.link_type == Self::LINK_TYPE_USER_TYPE_CLOCK_IN || link.link_type == Self::LINK_TYPE_USER_TYPE_CLOCK_OUT || ((link.link_type == Self::LINK_TYPE_CHAT_LIST_POST_RECIPIENT || link.link_type == Self::LINK_TYPE_CHAT_POST_SHIFT) && (posts.iter().any(|post| post.id == link.a_id) || invites.iter().any(|invite| invite.a_id == link.a_id)))),
                    found,
                )
                .await?;
            found[..count].iter_mut().for_each(|link| unsafe { link.assume_init_mut() }.list_link());
            Ok(count)
        }

        pub fn post_list_link(&mut self) {}

        #[tracing::instrument(
            skip_all,
            fields(
                user = tracing::field::Empty,
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_post_list_link(
            State(state): State<AppState>,
            TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
            body: Bytes,
        ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
            let span = tracing::Span::current();
            if body.len() != std::mem::size_of::<GraphListLink>() {
                span.record("status", 400).record("message", tracing::field::display(format_args!("PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride, got {}", body.len())));
                return Err((StatusCode::BAD_REQUEST, "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride"));
            }
            let user_list_id = state.require(bearer.token(), &span, super::user::UserListId::MASK_USER_TYPE_MANAGEMENT | super::user::UserListId::MASK_USER_TYPE_STAFF, "only management and staff may create links").await?;
            let graph_list_link = Self::handle_post_list_link(state.database.as_ref(), user_list_id.id, user_list_id.user_type, unsafe { std::ptr::read_unaligned(body.as_ptr() as *const GraphListLink) }).await.map_err(|error| {
                span.record("status", 500).record("message", error);
                (StatusCode::INTERNAL_SERVER_ERROR, error)
            })?;
            span.record("status", 200);
            Ok(axum::response::Response::new(axum::body::Body::from(unsafe { std::slice::from_raw_parts(&graph_list_link as *const GraphListLink as *const u8, std::mem::size_of::<GraphListLink>()) }.to_vec())))
        }

        pub async fn handle_post_list_link(
            db_service: &(impl DbService + IdService),
            user_id: u64,
            user_type: u8,
            body: GraphListLink,
        ) -> Result<GraphListLink, &'static str> {
            if user_type == super::user::UserListId::USER_TYPE_STAFF {
                match body.link_type {
                    Self::LINK_TYPE_ASSET_CAN_READ => match db_service.id::<AssetListFile>(body.a_id).await? {
                        Some(file) if file.kind == u16::from(super::super::kind::KIND_ASSET_LIST_FILE) && file.user_id == user_id => {}
                        _ => return Err("staff may give read only on their own files"),
                    },
                    Self::LINK_TYPE_CHAT_LIST_POST_RECIPIENT | Self::LINK_TYPE_CHAT_POST_SHIFT => match db_service.id::<super::chat::ChatListPost>(body.a_id).await? {
                        Some(post) if post.kind == u16::from(super::super::kind::KIND_CHAT_LIST_POST) && post.user_id == user_id => {}
                        _ => return Err("staff may link only their own chats"),
                    },
                    _ => return Err("staff may create only read, recipient and shift links"),
                }
            }
            let next_id = db_service.next_id().await;
            let mut graph_list_link = body;
            graph_list_link.id = next_id.id();
            graph_list_link.kind = u16::from(super::super::kind::KIND_GRAPH_LIST_LINK);
            db_service.create_with_id(unsafe { std::slice::from_raw_parts((&graph_list_link as *const GraphListLink) as *const u8, std::mem::size_of::<GraphListLink>()) }).await?;
            next_id.commit();
            graph_list_link.post_list_link();
            Ok(graph_list_link)
        }

        pub fn put_list_link(&mut self) {}

        pub fn patch_list_link_a_id(&mut self) {}

        pub fn patch_list_link_b_id(&mut self) {}

        pub fn patch_list_link_link_type(&mut self) {}
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct GraphListGroup {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        pub name: [u8; 32],   // Offset 16..48 (32 bytes)
        _pad: [u8; 16],       // Offset 48..64 (16 bytes)
    }

    impl GraphListGroup {
        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;
        pub const OP_STARTS_WITH: u8 = 6;
        pub const OP_CONTAINS: u8 = 7;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_NAME: u32 = 1;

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

        pub fn passes_text<const N: usize>(
            ops: u64,
            field: u32,
            actual: &[u8; N],
            wanted: &[u8; N],
        ) -> bool {
            let actual_len = match actual.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            let wanted_len = match wanted.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_STARTS_WITH => actual[..actual_len].starts_with(&wanted[..wanted_len]),
                Self::OP_CONTAINS => {
                    wanted_len == 0
                        || actual[..actual_len]
                            .windows(wanted_len)
                            .any(|window| window == &wanted[..wanted_len])
                }
                _ => false,
            }
        }

        pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
            Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
                && Self::passes_text(ops, Self::FIELD_NAME, &self.name, &wanted.name)
        }

        pub fn list_group(&mut self) {}

        pub fn post_list_group(&mut self) {}

        pub fn put_list_group(&mut self) {}

        pub fn patch_list_group_name(&mut self) {}
    }
}

pub mod locale {
    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct LocaleListLang {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        pub code2: [u8; 2],   // Offset 16..18 (2 bytes)
        _pad: [u8; 46],       // Offset 18..64 (46 bytes)
    }

    impl LocaleListLang {
        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;
        pub const OP_STARTS_WITH: u8 = 6;
        pub const OP_CONTAINS: u8 = 7;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_CODE2: u32 = 1;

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

        pub fn passes_text<const N: usize>(
            ops: u64,
            field: u32,
            actual: &[u8; N],
            wanted: &[u8; N],
        ) -> bool {
            let actual_len = match actual.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            let wanted_len = match wanted.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_STARTS_WITH => actual[..actual_len].starts_with(&wanted[..wanted_len]),
                Self::OP_CONTAINS => {
                    wanted_len == 0
                        || actual[..actual_len]
                            .windows(wanted_len)
                            .any(|window| window == &wanted[..wanted_len])
                }
                _ => false,
            }
        }

        pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
            Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
                && Self::passes_text(ops, Self::FIELD_CODE2, &self.code2, &wanted.code2)
        }

        pub fn list_lang(&mut self) {}

        pub fn post_list_lang(&mut self) {}

        pub fn put_list_lang(&mut self) {}

        pub fn patch_list_lang_code2(&mut self) {}
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct LocaleListWord {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        pub lang_id: u64,     // Offset 16..24 (8 bytes)
        pub text: [u8; 40],   // Offset 24..64 (40 bytes)
    }

    impl LocaleListWord {
        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;
        pub const OP_STARTS_WITH: u8 = 6;
        pub const OP_CONTAINS: u8 = 7;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_LANG_ID: u32 = 1;
        pub const FIELD_TEXT: u32 = 2;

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

        pub fn passes_text<const N: usize>(
            ops: u64,
            field: u32,
            actual: &[u8; N],
            wanted: &[u8; N],
        ) -> bool {
            let actual_len = match actual.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            let wanted_len = match wanted.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_STARTS_WITH => actual[..actual_len].starts_with(&wanted[..wanted_len]),
                Self::OP_CONTAINS => {
                    wanted_len == 0
                        || actual[..actual_len]
                            .windows(wanted_len)
                            .any(|window| window == &wanted[..wanted_len])
                }
                _ => false,
            }
        }

        pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
            Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
                && Self::passes(ops, Self::FIELD_LANG_ID, self.lang_id, wanted.lang_id)
                && Self::passes_text(ops, Self::FIELD_TEXT, &self.text, &wanted.text)
        }

        pub fn list_word(&mut self) {}

        pub fn post_list_word(&mut self) {}

        pub fn put_list_word(&mut self) {}

        pub fn patch_list_word_lang_id(&mut self) {}

        pub fn patch_list_word_text(&mut self) {}
    }
}

pub mod payment {
    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct PaymentListPayment {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        /// who paid
        pub user_id: u64,     // Offset 16..24 (8 bytes)
        /// what was paid for, such as a rules session
        pub b_id: u64,        // Offset 24..32 (8 bytes)
        pub pence: u64,       // Offset 32..40 (8 bytes)
        /// when the payment landed, UTC milliseconds
        pub timestamp: u64,   // Offset 40..48 (8 bytes)
        /// paid up to this time, UTC milliseconds
        pub until: u64,       // Offset 48..56 (8 bytes)
        _pad: [u8; 8],        // Offset 56..64 (8 bytes)
    }

    impl PaymentListPayment {
        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_USER_ID: u32 = 1;
        pub const FIELD_B_ID: u32 = 2;
        pub const FIELD_PENCE: u32 = 3;
        pub const FIELD_TIMESTAMP: u32 = 4;
        pub const FIELD_UNTIL: u32 = 5;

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
                && Self::passes(ops, Self::FIELD_USER_ID, self.user_id, wanted.user_id)
                && Self::passes(ops, Self::FIELD_B_ID, self.b_id, wanted.b_id)
                && Self::passes(ops, Self::FIELD_PENCE, self.pence, wanted.pence)
                && Self::passes(ops, Self::FIELD_TIMESTAMP, self.timestamp, wanted.timestamp)
                && Self::passes(ops, Self::FIELD_UNTIL, self.until, wanted.until)
        }

        pub fn list_payment(&mut self) {}

        pub fn post_list_payment(&mut self) {}

        pub fn put_list_payment(&mut self) {}

        pub fn patch_list_payment_user_id(&mut self) {}

        pub fn patch_list_payment_b_id(&mut self) {}

        pub fn patch_list_payment_pence(&mut self) {}

        pub fn patch_list_payment_timestamp(&mut self) {}

        pub fn patch_list_payment_until(&mut self) {}
    }
}

pub mod ui {
    use axum::body::Bytes;
    use axum::extract::State;
    use axum::http::StatusCode;
    use axum_extra::headers::authorization::Bearer;
    use axum_extra::headers::Authorization;
    use axum_extra::TypedHeader;

    use super::asset::AssetListFile;
    use super::commands::serve::AppState;
    use super::db_service::DbService;
    use super::id_service::IdService;

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct UiListInstance {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        /// whose output this is; the only writer of its file
        pub user_id: u64,     // Offset 16..24 (8 bytes)
        /// the screen it is the output of
        pub screen_id: u64,   // Offset 24..32 (8 bytes)
        /// the screen's first argument
        pub arg_a: u64,       // Offset 32..40 (8 bytes)
        /// the HCL text file holding the output
        pub asset_id: u64,    // Offset 40..48 (8 bytes)
        _pad: [u8; 16],       // Offset 48..64 (16 bytes)
    }

    impl UiListInstance {
        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_USER_ID: u32 = 1;
        pub const FIELD_SCREEN_ID: u32 = 2;
        pub const FIELD_ARG_A: u32 = 3;
        pub const FIELD_ASSET_ID: u32 = 4;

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
                && Self::passes(ops, Self::FIELD_USER_ID, self.user_id, wanted.user_id)
                && Self::passes(ops, Self::FIELD_SCREEN_ID, self.screen_id, wanted.screen_id)
                && Self::passes(ops, Self::FIELD_ARG_A, self.arg_a, wanted.arg_a)
                && Self::passes(ops, Self::FIELD_ASSET_ID, self.asset_id, wanted.asset_id)
        }

        #[tracing::instrument(
            skip_all,
            fields(
                user = tracing::field::Empty,
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_list_instance(
            State(state): State<AppState>,
            TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
            headers: axum::http::HeaderMap,
        ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
            let span = tracing::Span::current();
            let mut wanted: UiListInstance = unsafe { std::mem::zeroed() };
            if let Some(filter) = headers.get("filter") {
                if filter.len() != 128 {
                    span.record("status", 400).record("message", tracing::field::display(format_args!("FILTER_SIZE_MISMATCH: Expected exact 128 hex characters got {}", filter.len())));
                    return Err((StatusCode::BAD_REQUEST, "FILTER_SIZE_MISMATCH: Expected exact 128 hex characters"));
                }
                hex::decode_to_slice(filter.as_bytes(), unsafe { std::slice::from_raw_parts_mut(&mut wanted as *mut UiListInstance as *mut u8, 64) }).map_err(|error| {
                    span.record("status", 400).record("message", tracing::field::display(&error));
                    (StatusCode::BAD_REQUEST, "FILTER_NOT_HEX")
                })?;
            }
            let ops: u64 = unsafe { std::ptr::read_unaligned((&wanted as *const UiListInstance as *const u8).add(8) as *const u64) };
            let user_list_id = state.require(bearer.token(), &span, super::user::UserListId::MASK_USER_TYPE_SERVICE_USER | super::user::UserListId::MASK_USER_TYPE_STAFF | super::user::UserListId::MASK_USER_TYPE_CANDIDATE | super::user::UserListId::MASK_USER_TYPE_MANAGEMENT | super::user::UserListId::MASK_USER_TYPE_COMPANY, "only a user may list instances").await?;
            let mut found: [std::mem::MaybeUninit<UiListInstance>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let count = Self::handle_list_instance(state.database.as_ref(), user_list_id.id, user_list_id.user_type, &wanted, ops, &mut found).await.map_err(|error| {
                span.record("status", 500).record("message", error);
                (StatusCode::INTERNAL_SERVER_ERROR, error)
            })?;
            span.record("status", 200);
            let bytes = unsafe { std::slice::from_raw_parts(found.as_ptr() as *const u8, count * std::mem::size_of::<UiListInstance>()) };
            Ok(axum::response::Response::new(axum::body::Body::from(Bytes::copy_from_slice(bytes))))
        }

        pub async fn handle_list_instance(db_service: &impl DbService, user_id: u64, user_type: u8, wanted: &UiListInstance, ops: u64, found: &mut [std::mem::MaybeUninit<UiListInstance>; 1000]) -> Result<usize, &'static str> {
            let count = db_service.filter1000(super::super::kind::KIND_UI_LIST_INSTANCE, |ui_list_instance: &UiListInstance| ui_list_instance.passes_filter(wanted, ops) && (user_type == super::user::UserListId::USER_TYPE_MANAGEMENT || ui_list_instance.user_id == user_id), found).await?;
            found[..count].iter_mut().for_each(|ui_list_instance| unsafe { ui_list_instance.assume_init_mut() }.list_instance());
            Ok(count)
        }

        #[tracing::instrument(
            skip_all,
            fields(
                user = tracing::field::Empty,
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_post_list_instance(
            State(state): State<AppState>,
            TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
            body: Bytes,
        ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
            let span = tracing::Span::current();
            if body.len() != std::mem::size_of::<UiListInstance>() {
                span.record("status", 400).record("message", tracing::field::display(format_args!("PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride got {}", body.len())));
                return Err((StatusCode::BAD_REQUEST, "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride"));
            }
            let user_list_id = state.require(bearer.token(), &span, super::user::UserListId::MASK_USER_TYPE_SERVICE_USER | super::user::UserListId::MASK_USER_TYPE_STAFF | super::user::UserListId::MASK_USER_TYPE_CANDIDATE | super::user::UserListId::MASK_USER_TYPE_MANAGEMENT | super::user::UserListId::MASK_USER_TYPE_COMPANY, "only a user may create instances").await?;
            let sent: UiListInstance = unsafe { std::ptr::read_unaligned(body.as_ptr() as *const UiListInstance) };
            AppState::require_owner(&user_list_id, &span, sent.user_id, "only management or the user may create their instance")?;
            let ui_list_instance = Self::handle_post_list_instance(state.database.as_ref(), sent).await.map_err(|error| {
                span.record("status", 500).record("message", error);
                (StatusCode::INTERNAL_SERVER_ERROR, error)
            })?;
            span.record("status", 200);
            let bytes = unsafe { std::slice::from_raw_parts(&ui_list_instance as *const UiListInstance as *const u8, std::mem::size_of::<UiListInstance>()) };
            Ok(axum::response::Response::new(axum::body::Body::from(Bytes::copy_from_slice(bytes))))
        }

        pub async fn handle_post_list_instance(db_service: &(impl DbService + IdService), body: UiListInstance) -> Result<UiListInstance, &'static str> {
            let next_id = db_service.next_id().await;
            let mut found: [std::mem::MaybeUninit<UiListInstance>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let count = db_service
                .filter1000(super::super::kind::KIND_UI_LIST_INSTANCE, |held: &UiListInstance| held.user_id == body.user_id && held.screen_id == body.screen_id && held.arg_a == body.arg_a, &mut found)
                .await?;
            if count != 0 {
                let mut held = unsafe { found[0].assume_init() };
                held.post_list_instance();
                return Ok(held);
            }
            let mut ui_list_instance = body;
            ui_list_instance.id = next_id.id();
            ui_list_instance.kind = u16::from(super::super::kind::KIND_UI_LIST_INSTANCE);
            db_service.create_with_id(unsafe { std::slice::from_raw_parts((&ui_list_instance as *const UiListInstance) as *const u8, 64) }).await?;
            next_id.commit();
            ui_list_instance.post_list_instance();
            Ok(ui_list_instance)
        }

        pub fn list_instance(&mut self) {}

        pub fn post_list_instance(&mut self) {}

        pub fn put_list_instance(&mut self) {}

        pub fn patch_list_instance_user_id(&mut self) {}

        pub fn patch_list_instance_screen_id(&mut self) {}

        pub fn patch_list_instance_arg_a(&mut self) {}

        pub fn patch_list_instance_asset_id(&mut self) {}
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct UiHclToAstDto {
        _pad: [u8; 64],
    }

    impl UiHclToAstDto {
        #[tracing::instrument(
            skip_all,
            fields(
                user = tracing::field::Empty,
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_hcl_to_ast(
            State(state): State<AppState>,
            mut multipart: axum::extract::Multipart,
        ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
            let span = tracing::Span::current();
            let mut sent = None;
            while let Ok(Some(field)) = multipart.next_field().await {
                if field.name() == Some("file") {
                    let ui_hcl_to_ast_dto = match sent {
                        Some(ui_hcl_to_ast_dto) => ui_hcl_to_ast_dto,
                        None => {
                            span.record("status", 400).record("message", "no 'dto' field before the 'file' field");
                            return Err((StatusCode::BAD_REQUEST, "no 'dto' field before the 'file' field"));
                        }
                    };
                    let source = field.bytes().await.map_err(|error| {
                        span.record("status", 400).record("message", tracing::field::display(&error));
                        (StatusCode::BAD_REQUEST, "the 'file' part could not be read")
                    })?;
                    let answer = Self::handle_hcl_to_ast(ui_hcl_to_ast_dto, &source).map_err(|error| {
                        span.record("status", 400).record("message", error);
                        (StatusCode::BAD_REQUEST, error)
                    })?;
                    span.record("status", 200);
                    return Ok(axum::response::Response::new(axum::body::Body::from(answer)));
                }
                if field.name() == Some("dto") {
                    let bytes = field.bytes().await.map_err(|error| {
                        span.record("status", 400).record("message", tracing::field::display(&error));
                        (StatusCode::BAD_REQUEST, "the 'dto' part could not be read")
                    })?;
                    if bytes.len() != std::mem::size_of::<UiHclToAstDto>() {
                        span.record("status", 400).record("message", tracing::field::display(format_args!("PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride, got {}", bytes.len())));
                        return Err((StatusCode::BAD_REQUEST, "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride"));
                    }
                    sent = Some(unsafe { std::ptr::read_unaligned(bytes.as_ptr() as *const UiHclToAstDto) });
                }
            }
            span.record("status", 400).record("message", "no 'file' field in the form");
            Err((StatusCode::BAD_REQUEST, "no 'file' field in the form"))
        }

        pub fn handle_hcl_to_ast(ui_hcl_to_ast_dto: UiHclToAstDto, source: &[u8]) -> Result<Bytes, &'static str> {
            use tokio_util::bytes::BufMut;
            let text = std::str::from_utf8(source).map_err(|_| "the hcl is not utf-8")?;
            let mut out = tokio_util::bytes::BytesMut::new().writer();
            super::commands::hcl_to_ast::command(text, &mut out)?;
            Ok(out.into_inner().freeze())
        }
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct UiAstToHclDto {
        _pad: [u8; 64],
    }

    impl UiAstToHclDto {
        #[tracing::instrument(
            skip_all,
            fields(
                user = tracing::field::Empty,
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_ast_to_hcl(
            State(state): State<AppState>,
            TypedHeader(Authorization(bearer)): TypedHeader<Authorization<Bearer>>,
            mut multipart: axum::extract::Multipart,
        ) -> Result<axum::response::Response, (StatusCode, &'static str)> {
            let span = tracing::Span::current();
            state
                .require(
                    bearer.token(),
                    &span,
                    super::user::UserListId::MASK_USER_TYPE_SERVICE_USER | super::user::UserListId::MASK_USER_TYPE_STAFF | super::user::UserListId::MASK_USER_TYPE_CANDIDATE | super::user::UserListId::MASK_USER_TYPE_MANAGEMENT | super::user::UserListId::MASK_USER_TYPE_COMPANY,
                    "only a logged-in user may write a screen's output",
                )
                .await?;
            let mut sent = None;
            while let Ok(Some(field)) = multipart.next_field().await {
                if field.name() == Some("file") {
                    let ui_ast_to_hcl_dto = match sent {
                        Some(ui_ast_to_hcl_dto) => ui_ast_to_hcl_dto,
                        None => {
                            span.record("status", 400).record("message", "no 'dto' field before the 'file' field");
                            return Err((StatusCode::BAD_REQUEST, "no 'dto' field before the 'file' field"));
                        }
                    };
                    let tree = field.bytes().await.map_err(|error| {
                        span.record("status", 400).record("message", tracing::field::display(&error));
                        (StatusCode::BAD_REQUEST, "the 'file' part could not be read")
                    })?;
                    let answer = Self::handle_ast_to_hcl(ui_ast_to_hcl_dto, &tree).map_err(|error| {
                        span.record("status", 400).record("message", error);
                        (StatusCode::BAD_REQUEST, error)
                    })?;
                    span.record("status", 200);
                    return Ok(axum::response::Response::new(axum::body::Body::from(answer)));
                }
                if field.name() == Some("dto") {
                    let bytes = field.bytes().await.map_err(|error| {
                        span.record("status", 400).record("message", tracing::field::display(&error));
                        (StatusCode::BAD_REQUEST, "the 'dto' part could not be read")
                    })?;
                    if bytes.len() != std::mem::size_of::<UiAstToHclDto>() {
                        span.record("status", 400).record("message", tracing::field::display(format_args!("PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride, got {}", bytes.len())));
                        return Err((StatusCode::BAD_REQUEST, "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride"));
                    }
                    sent = Some(unsafe { std::ptr::read_unaligned(bytes.as_ptr() as *const UiAstToHclDto) });
                }
            }
            span.record("status", 400).record("message", "no 'file' field in the form");
            Err((StatusCode::BAD_REQUEST, "no 'file' field in the form"))
        }

        pub fn handle_ast_to_hcl(ui_ast_to_hcl_dto: UiAstToHclDto, tree: &[u8]) -> Result<Bytes, &'static str> {
            use tokio_util::bytes::BufMut;
            let mut out = tokio_util::bytes::BytesMut::new().writer();
            super::commands::ast_to_hcl::command(tree, &mut out)?;
            Ok(out.into_inner().freeze())
        }
    }
}

pub mod user {
    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct UserListOrg {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        pub name: [u8; 48],   // Offset 16..64 (48 bytes)
    }

    impl UserListOrg {
        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;
        pub const OP_STARTS_WITH: u8 = 6;
        pub const OP_CONTAINS: u8 = 7;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_NAME: u32 = 1;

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

        pub fn passes_text<const N: usize>(
            ops: u64,
            field: u32,
            actual: &[u8; N],
            wanted: &[u8; N],
        ) -> bool {
            let actual_len = match actual.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            let wanted_len = match wanted.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_STARTS_WITH => actual[..actual_len].starts_with(&wanted[..wanted_len]),
                Self::OP_CONTAINS => {
                    wanted_len == 0
                        || actual[..actual_len]
                            .windows(wanted_len)
                            .any(|window| window == &wanted[..wanted_len])
                }
                _ => false,
            }
        }

        pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
            Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
                && Self::passes_text(ops, Self::FIELD_NAME, &self.name, &wanted.name)
        }

        pub fn list_org(&mut self) {}

        pub fn post_list_org(&mut self) {}

        pub fn put_list_org(&mut self) {}

        pub fn patch_list_org_name(&mut self) {}
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct UserListId {
        pub id: u64,            // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,          // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6],   // Offset 10..16 (6 bytes - Header Total: 16B)
        pub user_type: u8,      // Offset 16..17 (1 byte)
        pub password: [u8; 32], // Offset 17..49 (32 bytes)
        _password_pad: [u8; 7], // Offset 49..56 (7 bytes)
        /// the person document, a text file of 16 lines, one value per line, by position
        /// ```
        /// pub struct PersonDocument<'a> {
        ///     pub full_primary_name: &'a str,   // line 0
        ///     pub middle_names: &'a str,        // line 1
        ///     pub family_name: &'a str,         // line 2, the surname
        ///     pub display_name: &'a str,        // line 3, the preferred name
        ///     pub date_of_birth: &'a str,       // line 4, YYYY-MM-DD
        ///     pub gender: u8,                   // line 5, 0 unspecified, 1 male, 2 female, 3 other
        ///     pub nationality: &'a str,         // line 6
        ///     pub primary_email: &'a str,       // line 7
        ///     pub primary_phone: &'a str,       // line 8
        ///     pub address_line_1: &'a str,      // line 9
        ///     pub address_line_2: &'a str,      // line 10
        ///     pub city: &'a str,                // line 11, city or town
        ///     pub region: &'a str,              // line 12, state, province or region
        ///     pub postal_code: &'a str,         // line 13
        ///     pub country_code: &'a str,        // line 14
        ///     pub codename: &'a str,            // line 15, names the person without pii
        /// }
        /// ```
        pub asset_id: u64,      // Offset 56..64 (8 bytes)
    }

    impl UserListId {
        pub const USER_TYPE_SERVICE_USER: u8 = 0;
        pub const USER_TYPE_STAFF: u8 = 1;
        pub const USER_TYPE_CANDIDATE: u8 = 2;
        pub const USER_TYPE_MANAGEMENT: u8 = 3;
        pub const USER_TYPE_COMPANY: u8 = 4;
        pub const USER_TYPE_BOT: u8 = 5;

        pub const MASK_USER_TYPE_SERVICE_USER: u8 = 1 << Self::USER_TYPE_SERVICE_USER;
        pub const MASK_USER_TYPE_STAFF: u8 = 1 << Self::USER_TYPE_STAFF;
        pub const MASK_USER_TYPE_CANDIDATE: u8 = 1 << Self::USER_TYPE_CANDIDATE;
        pub const MASK_USER_TYPE_MANAGEMENT: u8 = 1 << Self::USER_TYPE_MANAGEMENT;
        pub const MASK_USER_TYPE_COMPANY: u8 = 1 << Self::USER_TYPE_COMPANY;
        pub const MASK_USER_TYPE_BOT: u8 = 1 << Self::USER_TYPE_BOT;

        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_USER_TYPE: u32 = 1;
        pub const FIELD_PASSWORD: u32 = 2;
        pub const FIELD_ASSET_ID: u32 = 3;

        pub fn passes<T: PartialOrd>(ops: u64, field: u32, actual: T, wanted: T) -> bool {
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                _ if field == Self::FIELD_PASSWORD => false,
                Self::OP_GT => actual > wanted,
                Self::OP_GTE => actual >= wanted,
                Self::OP_LT => actual < wanted,
                Self::OP_LTE => actual <= wanted,
                _ => false,
            }
        }

        pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
            Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
                && Self::passes(ops, Self::FIELD_USER_TYPE, self.user_type, wanted.user_type)
                && Self::passes(ops, Self::FIELD_PASSWORD, self.password, wanted.password)
                && Self::passes(ops, Self::FIELD_ASSET_ID, self.asset_id, wanted.asset_id)
        }

        pub fn list_id(&mut self) {
            self.password = [0; 32];
        }

        pub const DISPLAY_NAME_BYTES: usize = 256;

        pub async fn display_name(db_service: &impl super::db_service::DbService, media_dir: &str, user_id: u64, name: &mut [u8; Self::DISPLAY_NAME_BYTES]) -> Result<usize, &'static str> {
            let id_length = {
                let mut unwritten = &mut name[..];
                std::io::Write::write_fmt(&mut unwritten, format_args!("{user_id}")).map_err(|_| "the user id is longer than 256 digits")?;
                Self::DISPLAY_NAME_BYTES - unwritten.len()
            };
            let user_list_id = match db_service.id::<UserListId>(user_id).await? {
                Some(user_list_id) if user_list_id.kind == u16::from(super::super::kind::KIND_USER_LIST_ID) => user_list_id,
                _ => return Ok(id_length),
            };
            if user_list_id.asset_id == 0 {
                return Ok(id_length);
            }
            let person_document_file = match db_service.id::<super::asset::AssetListFile>(user_list_id.asset_id).await? {
                Some(file) if file.kind == u16::from(super::super::kind::KIND_ASSET_LIST_FILE) && file.asset_type == super::asset::AssetListFile::ASSET_TYPE_TEXT => file,
                _ => return Err("a person document is not a text file"),
            };
            let mut file_name_bytes = [0u8; 24];
            let file_name = person_document_file.file_name(&mut file_name_bytes)?;
            let mut path_bytes = [0u8; 512];
            let path_length = {
                let mut unwritten = &mut path_bytes[..];
                std::io::Write::write_fmt(&mut unwritten, format_args!("{media_dir}/{file_name}")).map_err(|_| "the person document path is longer than 512 bytes")?;
                512 - unwritten.len()
            };
            let path = std::str::from_utf8(&path_bytes[..path_length]).map_err(|_| "the person document path is not utf-8")?;
            let mut file = tokio::fs::File::open(path).await.map_err(|error| {
                tracing::Span::current().record("message", tracing::field::display(&error));
                "the person document could not be opened"
            })?;
            let mut document = [0u8; Self::DISPLAY_NAME_BYTES];
            let mut length = 0;
            while document[..length].iter().filter(|byte| **byte == b'\n').count() < 4 {
                if length == Self::DISPLAY_NAME_BYTES {
                    return Err("lines 0 to 3 of a person document are longer than 256 bytes");
                }
                let read = tokio::io::AsyncReadExt::read(&mut file, &mut document[length..]).await.map_err(|error| {
                    tracing::Span::current().record("message", tracing::field::display(&error));
                    "the person document could not be read"
                })?;
                if read == 0 {
                    return Err("a person document has fewer than 4 lines");
                }
                length += read;
            }
            let display_name = document[..length].split(|byte| *byte == b'\n').nth(3).ok_or("a person document has fewer than 4 lines")?.trim_ascii();
            if display_name.is_empty() {
                return Ok(id_length);
            }
            name[..display_name.len()].copy_from_slice(display_name);
            Ok(display_name.len())
        }

        #[tracing::instrument(
            skip_all,
            fields(
                user = tracing::field::Empty,
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_list_id(
            axum::extract::State(state): axum::extract::State<super::commands::serve::AppState>,
            axum_extra::TypedHeader(axum_extra::headers::Authorization(bearer)): axum_extra::TypedHeader<axum_extra::headers::Authorization<axum_extra::headers::authorization::Bearer>>,
            headers: axum::http::HeaderMap,
        ) -> Result<axum::response::Response, (axum::http::StatusCode, &'static str)> {
            let span = tracing::Span::current();
            let mut wanted: UserListId = unsafe { std::mem::zeroed() };
            if let Some(filter) = headers.get("filter") {
                if filter.len() != 128 {
                    span.record("status", 400).record("message", tracing::field::display(format_args!("{} got {}", "FILTER_SIZE_MISMATCH: Expected exact 128 hex characters", filter.len())));
                    return Err((axum::http::StatusCode::BAD_REQUEST, "FILTER_SIZE_MISMATCH: Expected exact 128 hex characters"));
                }
                hex::decode_to_slice(filter.as_bytes(), unsafe { std::slice::from_raw_parts_mut(&mut wanted as *mut UserListId as *mut u8, std::mem::size_of::<UserListId>()) }).map_err(|error| {
                    span.record("status", 400).record("message", tracing::field::display(&error));
                    (axum::http::StatusCode::BAD_REQUEST, "FILTER_NOT_HEX")
                })?;
            }
            let ops: u64 = unsafe { std::ptr::read_unaligned((&wanted as *const UserListId as *const u8).add(8) as *const u64) };
            state.require(bearer.token(), &span, Self::MASK_USER_TYPE_MANAGEMENT | Self::MASK_USER_TYPE_STAFF, "only management and staff may list ids").await?;
            let mut found: [std::mem::MaybeUninit<UserListId>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let count = Self::handle_list_id(state.database.as_ref(), &wanted, ops, &mut found).await.map_err(|error| {
                span.record("status", 500).record("message", error);
                (axum::http::StatusCode::INTERNAL_SERVER_ERROR, error)
            })?;
            span.record("status", 200);
            Ok(axum::response::Response::new(axum::body::Body::from(unsafe { std::slice::from_raw_parts(found.as_ptr() as *const u8, count * std::mem::size_of::<UserListId>()) }.to_vec())))
        }

        pub async fn handle_list_id(
            db_service: &impl super::db_service::DbService,
            wanted: &UserListId,
            ops: u64,
            found: &mut [std::mem::MaybeUninit<UserListId>; 1000],
        ) -> Result<usize, &'static str> {
            let count = db_service.filter1000(super::super::kind::KIND_USER_LIST_ID, |user_list_id: &UserListId| user_list_id.passes_filter(wanted, ops), found).await?;
            found[..count].iter_mut().for_each(|user_list_id| unsafe { user_list_id.assume_init_mut() }.list_id());
            Ok(count)
        }

        pub fn post_list_id(&mut self) {}

        pub fn put_list_id(&mut self) {}

        pub fn patch_list_id_user_type(&mut self) {}

        pub fn patch_list_id_password(&mut self) {}

        pub fn patch_list_id_asset_id(&mut self) {}
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct UserListOrgLink {
        pub id: u64,          // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,        // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6], // Offset 10..16 (6 bytes - Header Total: 16B)
        pub org_id: u64,      // Offset 16..24 (8 bytes)
        pub b_id: u64,        // Offset 24..32 (8 bytes)
        pub b_kind: u8,       // Offset 32..33 (1 byte)
        _pad: [u8; 31],       // Offset 33..64 (31 bytes)
    }

    impl UserListOrgLink {
        pub const B_KIND_USER: u8 = 0;
        pub const B_KIND_SHIFT: u8 = 1;
        pub const B_KIND_WHITELIST: u8 = 2;
        pub const B_KIND_ROTA: u8 = 3;

        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_ORG_ID: u32 = 1;
        pub const FIELD_B_ID: u32 = 2;
        pub const FIELD_B_KIND: u32 = 3;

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
                && Self::passes(ops, Self::FIELD_ORG_ID, self.org_id, wanted.org_id)
                && Self::passes(ops, Self::FIELD_B_ID, self.b_id, wanted.b_id)
                && Self::passes(ops, Self::FIELD_B_KIND, self.b_kind, wanted.b_kind)
        }

        pub fn list_org_link(&mut self) {}

        pub fn post_list_org_link(&mut self) {}

        pub fn put_list_org_link(&mut self) {}

        pub fn patch_list_org_link_org_id(&mut self) {}

        pub fn patch_list_org_link_b_id(&mut self) {}

        pub fn patch_list_org_link_b_kind(&mut self) {}
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct UserListPersonal {
        pub id: u64,              // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,            // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6],     // Offset 10..16 (6 bytes - Header Total: 16B)
        pub user_id: u64,         // Offset 16..24 (8 bytes - the UserListId this belongs to)
        pub date_of_birth: u16,   // Offset 24..26 (2 bytes - date of birth bitmask)
        pub gender: u8,           // Offset 26..27 (1 byte)
        pub first_name: [u8; 12], // Offset 27..39 (12 bytes)
        pub last_name: [u8; 12],  // Offset 39..51 (12 bytes)
        _pad: [u8; 13],           // Offset 51..64 (13 bytes)
    }

    impl UserListPersonal {
        pub const GENDER_FEMALE: u8 = 0;
        pub const GENDER_MALE: u8 = 1;

        pub const DATE_OF_BIRTH_YEAR_FROM: u16 = 1900;
        pub const SHIFT_DATE_OF_BIRTH_MONTH: u16 = 5;
        pub const SHIFT_DATE_OF_BIRTH_YEAR: u16 = 9;
        pub const MASK_DATE_OF_BIRTH_DAY: u16 = 0x1F;
        pub const MASK_DATE_OF_BIRTH_MONTH: u16 = 0xF << Self::SHIFT_DATE_OF_BIRTH_MONTH;
        pub const MASK_DATE_OF_BIRTH_YEAR: u16 = 0x7F << Self::SHIFT_DATE_OF_BIRTH_YEAR;

        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;
        pub const OP_STARTS_WITH: u8 = 6;
        pub const OP_CONTAINS: u8 = 7;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_USER_ID: u32 = 1;
        pub const FIELD_DATE_OF_BIRTH: u32 = 2;
        pub const FIELD_GENDER: u32 = 3;
        pub const FIELD_FIRST_NAME: u32 = 4;
        pub const FIELD_LAST_NAME: u32 = 5;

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

        pub fn passes_text<const N: usize>(
            ops: u64,
            field: u32,
            actual: &[u8; N],
            wanted: &[u8; N],
        ) -> bool {
            let actual_len = match actual.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            let wanted_len = match wanted.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_STARTS_WITH => actual[..actual_len].starts_with(&wanted[..wanted_len]),
                Self::OP_CONTAINS => {
                    wanted_len == 0
                        || actual[..actual_len]
                            .windows(wanted_len)
                            .any(|window| window == &wanted[..wanted_len])
                }
                _ => false,
            }
        }

        pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
            Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
                && Self::passes(ops, Self::FIELD_USER_ID, self.user_id, wanted.user_id)
                && Self::passes(
                    ops,
                    Self::FIELD_DATE_OF_BIRTH,
                    self.date_of_birth,
                    wanted.date_of_birth,
                )
                && Self::passes(ops, Self::FIELD_GENDER, self.gender, wanted.gender)
                && Self::passes_text(
                    ops,
                    Self::FIELD_FIRST_NAME,
                    &self.first_name,
                    &wanted.first_name,
                )
                && Self::passes_text(
                    ops,
                    Self::FIELD_LAST_NAME,
                    &self.last_name,
                    &wanted.last_name,
                )
        }

        pub fn list_personal(&mut self) {}

        #[tracing::instrument(
            skip_all,
            fields(
                user = tracing::field::Empty,
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_list_personal(
            axum::extract::State(state): axum::extract::State<super::commands::serve::AppState>,
            axum_extra::TypedHeader(axum_extra::headers::Authorization(bearer)): axum_extra::TypedHeader<axum_extra::headers::Authorization<axum_extra::headers::authorization::Bearer>>,
            headers: axum::http::HeaderMap,
        ) -> Result<axum::response::Response, (axum::http::StatusCode, &'static str)> {
            let span = tracing::Span::current();
            let mut wanted: UserListPersonal = unsafe { std::mem::zeroed() };
            if let Some(filter) = headers.get("filter") {
                if filter.len() != 128 {
                    span.record("status", 400).record("message", tracing::field::display(format_args!("{} got {}", "FILTER_SIZE_MISMATCH: Expected exact 128 hex characters", filter.len())));
                    return Err((axum::http::StatusCode::BAD_REQUEST, "FILTER_SIZE_MISMATCH: Expected exact 128 hex characters"));
                }
                hex::decode_to_slice(filter.as_bytes(), unsafe { std::slice::from_raw_parts_mut(&mut wanted as *mut UserListPersonal as *mut u8, 64) }).map_err(|error| {
                    span.record("status", 400).record("message", tracing::field::display(&error));
                    (axum::http::StatusCode::BAD_REQUEST, "FILTER_NOT_HEX")
                })?;
            }
            let ops: u64 = unsafe { std::ptr::read_unaligned((&wanted as *const UserListPersonal as *const u8).add(8) as *const u64) };
            let user_list_id = state.require(bearer.token(), &span, UserListId::MASK_USER_TYPE_MANAGEMENT | UserListId::MASK_USER_TYPE_STAFF, "only management and staff may list personals").await?;
            let mut found: [std::mem::MaybeUninit<UserListPersonal>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let count = Self::handle_list_personal(state.database.as_ref(), user_list_id.id, user_list_id.user_type, &wanted, ops, &mut found).await.map_err(|error| {
                span.record("status", 500).record("message", error);
                (axum::http::StatusCode::INTERNAL_SERVER_ERROR, error)
            })?;
            span.record("status", 200);
            Ok(axum::response::Response::new(axum::body::Body::from(unsafe { std::slice::from_raw_parts(found.as_ptr() as *const u8, count * std::mem::size_of::<UserListPersonal>()) }.to_vec())))
        }

        pub async fn handle_list_personal(
            db_service: &impl super::db_service::DbService,
            user_id: u64,
            user_type: u8,
            wanted: &UserListPersonal,
            ops: u64,
            found: &mut [std::mem::MaybeUninit<UserListPersonal>; 1000],
        ) -> Result<usize, &'static str> {
            let mut found_own: [std::mem::MaybeUninit<super::care::CareListShift>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let own_count = match user_type {
                UserListId::USER_TYPE_STAFF => {
                    db_service
                        .filter1000(super::super::kind::KIND_CARE_LIST_SHIFT, |care_list_shift: &super::care::CareListShift| care_list_shift.staff_id == user_id, &mut found_own)
                        .await?
                }
                _ => 0,
            };
            let own = unsafe { std::slice::from_raw_parts(found_own.as_ptr() as *const super::care::CareListShift, own_count) };
            let mut found_shared: [std::mem::MaybeUninit<super::care::CareListShift>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let shared_count = match user_type {
                UserListId::USER_TYPE_STAFF => {
                    db_service
                        .filter1000(super::super::kind::KIND_CARE_LIST_SHIFT, |care_list_shift: &super::care::CareListShift| own.iter().any(|own_shift| own_shift.rota_id == care_list_shift.rota_id && own_shift.slot_id == care_list_shift.slot_id), &mut found_shared)
                        .await?
                }
                _ => 0,
            };
            let shared = unsafe { std::slice::from_raw_parts(found_shared.as_ptr() as *const super::care::CareListShift, shared_count) };
            let mut found_slots: [std::mem::MaybeUninit<super::care::CareListSlot>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let slot_count = match user_type {
                UserListId::USER_TYPE_STAFF => {
                    db_service
                        .filter1000(super::super::kind::KIND_CARE_LIST_SLOT, |care_list_slot: &super::care::CareListSlot| own.iter().any(|own_shift| own_shift.slot_id == care_list_slot.id), &mut found_slots)
                        .await?
                }
                _ => 0,
            };
            let slots = unsafe { std::slice::from_raw_parts(found_slots.as_ptr() as *const super::care::CareListSlot, slot_count) };
            let count = db_service
                .filter1000(
                    super::super::kind::KIND_USER_LIST_PERSONAL,
                    |user_list_personal: &UserListPersonal| {
                        user_list_personal.passes_filter(wanted, ops)
                            && (user_type != UserListId::USER_TYPE_STAFF
                                || user_list_personal.user_id == user_id
                                || shared.iter().any(|shift| shift.staff_id == user_list_personal.user_id)
                                || slots.iter().any(|slot| slot.user_id == user_list_personal.user_id))
                    },
                    found,
                )
                .await?;
            found[..count].iter_mut().for_each(|user_list_personal| unsafe { user_list_personal.assume_init_mut() }.list_personal());
            Ok(count)
        }

        pub fn post_list_personal(&mut self) {}

        pub fn put_list_personal(&mut self) {}

        pub fn patch_list_personal_user_id(&mut self) {}

        pub fn patch_list_personal_date_of_birth(&mut self) {}

        pub fn patch_list_personal_gender(&mut self) {}

        pub fn patch_list_personal_first_name(&mut self) {}

        pub fn patch_list_personal_last_name(&mut self) {}
    }

    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct UserListMeta {
        pub id: u64,                        // Offset 0..8   (8 bytes - Physical Slot ID)
        pub kind: u16,                      // Offset 8..10  (2 bytes - Kind Tag + History Bit)
        _header_pad: [u8; 6],               // Offset 10..16 (6 bytes - Header Total: 16B)
        pub user_id: u64,                   // Offset 16..24 (8 bytes - the UserListId this belongs to)
        pub availability: u64,              // Offset 24..32 (8 bytes)
        pub break_mins: u16,                // Offset 32..34 (2 bytes)
        pub break_required_after_mins: u16, // Offset 34..36 (2 bytes)
        pub transport: u8,                  // Offset 36..37 (1 byte)
        pub distinct_staff_per_day: u8,     // Offset 37..38 (1 byte)
        pub staff_call_per_day: u8,         // Offset 38..39 (1 byte)
        pub username: [u8; 12],             // Offset 39..51 (12 bytes)
        _pad: [u8; 13],                     // Offset 51..64 (13 bytes)
    }

    impl UserListMeta {
        pub const AVAILABILITY_MONDAY_MORNING: u64 = 1 << 0;
        pub const AVAILABILITY_MONDAY_LUNCH: u64 = 1 << 1;
        pub const AVAILABILITY_MONDAY_TEA: u64 = 1 << 2;
        pub const AVAILABILITY_MONDAY_EVENING: u64 = 1 << 3;
        pub const AVAILABILITY_MONDAY_NIGHT: u64 = 1 << 4;
        pub const AVAILABILITY_TUESDAY_MORNING: u64 = 1 << 5;
        pub const AVAILABILITY_TUESDAY_LUNCH: u64 = 1 << 6;
        pub const AVAILABILITY_TUESDAY_TEA: u64 = 1 << 7;
        pub const AVAILABILITY_TUESDAY_EVENING: u64 = 1 << 8;
        pub const AVAILABILITY_TUESDAY_NIGHT: u64 = 1 << 9;
        pub const AVAILABILITY_WEDNESDAY_MORNING: u64 = 1 << 10;
        pub const AVAILABILITY_WEDNESDAY_LUNCH: u64 = 1 << 11;
        pub const AVAILABILITY_WEDNESDAY_TEA: u64 = 1 << 12;
        pub const AVAILABILITY_WEDNESDAY_EVENING: u64 = 1 << 13;
        pub const AVAILABILITY_WEDNESDAY_NIGHT: u64 = 1 << 14;
        pub const AVAILABILITY_THURSDAY_MORNING: u64 = 1 << 15;
        pub const AVAILABILITY_THURSDAY_LUNCH: u64 = 1 << 16;
        pub const AVAILABILITY_THURSDAY_TEA: u64 = 1 << 17;
        pub const AVAILABILITY_THURSDAY_EVENING: u64 = 1 << 18;
        pub const AVAILABILITY_THURSDAY_NIGHT: u64 = 1 << 19;
        pub const AVAILABILITY_FRIDAY_MORNING: u64 = 1 << 20;
        pub const AVAILABILITY_FRIDAY_LUNCH: u64 = 1 << 21;
        pub const AVAILABILITY_FRIDAY_TEA: u64 = 1 << 22;
        pub const AVAILABILITY_FRIDAY_EVENING: u64 = 1 << 23;
        pub const AVAILABILITY_FRIDAY_NIGHT: u64 = 1 << 24;
        pub const AVAILABILITY_SATURDAY_MORNING: u64 = 1 << 25;
        pub const AVAILABILITY_SATURDAY_LUNCH: u64 = 1 << 26;
        pub const AVAILABILITY_SATURDAY_TEA: u64 = 1 << 27;
        pub const AVAILABILITY_SATURDAY_EVENING: u64 = 1 << 28;
        pub const AVAILABILITY_SATURDAY_NIGHT: u64 = 1 << 29;
        pub const AVAILABILITY_SUNDAY_MORNING: u64 = 1 << 30;
        pub const AVAILABILITY_SUNDAY_LUNCH: u64 = 1 << 31;
        pub const AVAILABILITY_SUNDAY_TEA: u64 = 1 << 32;
        pub const AVAILABILITY_SUNDAY_EVENING: u64 = 1 << 33;
        pub const AVAILABILITY_SUNDAY_NIGHT: u64 = 1 << 34;

        pub const AVAILABILITY_MONDAY: u64 = 0x1F << 0;
        pub const AVAILABILITY_TUESDAY: u64 = 0x1F << 5;
        pub const AVAILABILITY_WEDNESDAY: u64 = 0x1F << 10;
        pub const AVAILABILITY_THURSDAY: u64 = 0x1F << 15;
        pub const AVAILABILITY_FRIDAY: u64 = 0x1F << 20;
        pub const AVAILABILITY_SATURDAY: u64 = 0x1F << 25;
        pub const AVAILABILITY_SUNDAY: u64 = 0x1F << 30;

        pub const TRANSPORT_PUBLIC: u8 = 0;

        pub const OP_NONE: u8 = 0;
        pub const OP_EQ: u8 = 1;
        pub const OP_GT: u8 = 2;
        pub const OP_GTE: u8 = 3;
        pub const OP_LT: u8 = 4;
        pub const OP_LTE: u8 = 5;
        pub const OP_STARTS_WITH: u8 = 6;
        pub const OP_CONTAINS: u8 = 7;

        pub const FIELD_ID: u32 = 0;
        pub const FIELD_USER_ID: u32 = 1;
        pub const FIELD_AVAILABILITY: u32 = 2;
        pub const FIELD_BREAK_MINS: u32 = 3;
        pub const FIELD_BREAK_REQUIRED_AFTER_MINS: u32 = 4;
        pub const FIELD_TRANSPORT: u32 = 5;
        pub const FIELD_DISTINCT_STAFF_PER_DAY: u32 = 6;
        pub const FIELD_STAFF_CALL_PER_DAY: u32 = 7;
        pub const FIELD_USERNAME: u32 = 8;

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

        pub fn passes_text<const N: usize>(
            ops: u64,
            field: u32,
            actual: &[u8; N],
            wanted: &[u8; N],
        ) -> bool {
            let actual_len = match actual.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            let wanted_len = match wanted.iter().position(|byte| *byte == 0) {
                Some(len) => len,
                None => N,
            };
            match ((ops >> (3 * field)) & 7) as u8 {
                Self::OP_NONE => true,
                Self::OP_EQ => actual == wanted,
                Self::OP_STARTS_WITH => actual[..actual_len].starts_with(&wanted[..wanted_len]),
                Self::OP_CONTAINS => {
                    wanted_len == 0
                        || actual[..actual_len]
                            .windows(wanted_len)
                            .any(|window| window == &wanted[..wanted_len])
                }
                _ => false,
            }
        }

        pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
            Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
                && Self::passes(ops, Self::FIELD_USER_ID, self.user_id, wanted.user_id)
                && Self::passes(
                    ops,
                    Self::FIELD_AVAILABILITY,
                    self.availability,
                    wanted.availability,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_BREAK_MINS,
                    self.break_mins,
                    wanted.break_mins,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_BREAK_REQUIRED_AFTER_MINS,
                    self.break_required_after_mins,
                    wanted.break_required_after_mins,
                )
                && Self::passes(ops, Self::FIELD_TRANSPORT, self.transport, wanted.transport)
                && Self::passes(
                    ops,
                    Self::FIELD_DISTINCT_STAFF_PER_DAY,
                    self.distinct_staff_per_day,
                    wanted.distinct_staff_per_day,
                )
                && Self::passes(
                    ops,
                    Self::FIELD_STAFF_CALL_PER_DAY,
                    self.staff_call_per_day,
                    wanted.staff_call_per_day,
                )
                && Self::passes_text(ops, Self::FIELD_USERNAME, &self.username, &wanted.username)
        }

        pub fn list_meta(&mut self) {}

        #[tracing::instrument(
            skip_all,
            fields(
                user = tracing::field::Empty,
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_list_meta(
            axum::extract::State(state): axum::extract::State<super::commands::serve::AppState>,
            axum_extra::TypedHeader(axum_extra::headers::Authorization(bearer)): axum_extra::TypedHeader<axum_extra::headers::Authorization<axum_extra::headers::authorization::Bearer>>,
            headers: axum::http::HeaderMap,
        ) -> Result<axum::response::Response, (axum::http::StatusCode, &'static str)> {
            let span = tracing::Span::current();
            let mut wanted: UserListMeta = unsafe { std::mem::zeroed() };
            if let Some(filter) = headers.get("filter") {
                if filter.len() != 128 {
                    span.record("status", 400).record("message", tracing::field::display(format_args!("{} got {}", "FILTER_SIZE_MISMATCH: Expected exact 128 hex characters", filter.len())));
                    return Err((axum::http::StatusCode::BAD_REQUEST, "FILTER_SIZE_MISMATCH: Expected exact 128 hex characters"));
                }
                hex::decode_to_slice(filter.as_bytes(), unsafe { std::slice::from_raw_parts_mut(&mut wanted as *mut UserListMeta as *mut u8, 64) }).map_err(|error| {
                    span.record("status", 400).record("message", tracing::field::display(&error));
                    (axum::http::StatusCode::BAD_REQUEST, "FILTER_NOT_HEX")
                })?;
            }
            let ops: u64 = unsafe { std::ptr::read_unaligned((&wanted as *const UserListMeta as *const u8).add(8) as *const u64) };
            let user_list_id = state.require(bearer.token(), &span, UserListId::MASK_USER_TYPE_MANAGEMENT | UserListId::MASK_USER_TYPE_STAFF, "only management and staff may list metas").await?;
            let mut found: [std::mem::MaybeUninit<UserListMeta>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let count = Self::handle_list_meta(state.database.as_ref(), user_list_id.id, user_list_id.user_type, &wanted, ops, &mut found).await.map_err(|error| {
                span.record("status", 500).record("message", error);
                (axum::http::StatusCode::INTERNAL_SERVER_ERROR, error)
            })?;
            span.record("status", 200);
            Ok(axum::response::Response::new(axum::body::Body::from(unsafe { std::slice::from_raw_parts(found.as_ptr() as *const u8, count * std::mem::size_of::<UserListMeta>()) }.to_vec())))
        }

        pub async fn handle_list_meta(
            db_service: &impl super::db_service::DbService,
            user_id: u64,
            user_type: u8,
            wanted: &UserListMeta,
            ops: u64,
            found: &mut [std::mem::MaybeUninit<UserListMeta>; 1000],
        ) -> Result<usize, &'static str> {
            let mut found_own: [std::mem::MaybeUninit<super::care::CareListShift>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let own_count = match user_type {
                UserListId::USER_TYPE_STAFF => {
                    db_service
                        .filter1000(super::super::kind::KIND_CARE_LIST_SHIFT, |care_list_shift: &super::care::CareListShift| care_list_shift.staff_id == user_id, &mut found_own)
                        .await?
                }
                _ => 0,
            };
            let own = unsafe { std::slice::from_raw_parts(found_own.as_ptr() as *const super::care::CareListShift, own_count) };
            let mut found_shared: [std::mem::MaybeUninit<super::care::CareListShift>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let shared_count = match user_type {
                UserListId::USER_TYPE_STAFF => {
                    db_service
                        .filter1000(super::super::kind::KIND_CARE_LIST_SHIFT, |care_list_shift: &super::care::CareListShift| own.iter().any(|own_shift| own_shift.rota_id == care_list_shift.rota_id && own_shift.slot_id == care_list_shift.slot_id), &mut found_shared)
                        .await?
                }
                _ => 0,
            };
            let shared = unsafe { std::slice::from_raw_parts(found_shared.as_ptr() as *const super::care::CareListShift, shared_count) };
            let mut found_slots: [std::mem::MaybeUninit<super::care::CareListSlot>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let slot_count = match user_type {
                UserListId::USER_TYPE_STAFF => {
                    db_service
                        .filter1000(super::super::kind::KIND_CARE_LIST_SLOT, |care_list_slot: &super::care::CareListSlot| own.iter().any(|own_shift| own_shift.slot_id == care_list_slot.id), &mut found_slots)
                        .await?
                }
                _ => 0,
            };
            let slots = unsafe { std::slice::from_raw_parts(found_slots.as_ptr() as *const super::care::CareListSlot, slot_count) };
            let count = db_service
                .filter1000(
                    super::super::kind::KIND_USER_LIST_META,
                    |user_list_meta: &UserListMeta| {
                        user_list_meta.passes_filter(wanted, ops)
                            && (user_type != UserListId::USER_TYPE_STAFF
                                || user_list_meta.user_id == user_id
                                || shared.iter().any(|shift| shift.staff_id == user_list_meta.user_id)
                                || slots.iter().any(|slot| slot.user_id == user_list_meta.user_id))
                    },
                    found,
                )
                .await?;
            found[..count].iter_mut().for_each(|user_list_meta| unsafe { user_list_meta.assume_init_mut() }.list_meta());
            Ok(count)
        }

        pub fn post_list_meta(&mut self) {}

        pub fn put_list_meta(&mut self) {}

        pub fn patch_list_meta_user_id(&mut self) {}

        pub fn patch_list_meta_availability(&mut self) {}

        pub fn patch_list_meta_break_mins(&mut self) {}

        pub fn patch_list_meta_break_required_after_mins(&mut self) {}

        pub fn patch_list_meta_transport(&mut self) {}

        pub fn patch_list_meta_distinct_staff_per_day(&mut self) {}

        pub fn patch_list_meta_staff_call_per_day(&mut self) {}

        pub fn patch_list_meta_username(&mut self) {}
    }

    /// the `file` part is this entry repeated, up to 1,000 times
    /// ```
    /// pub struct UserGetName1000FileEntry {
    ///     pub user_id: u64,    // as decimal text
    ///     pub delimiter: u8,   // b',' between two entries, none after the last
    /// }
    /// ```
    /// the answer is this entry repeated, once per given id, in the order given
    /// ```
    /// pub struct UserGetName1000AnswerEntry<'a> {
    ///     pub display_name: &'a str,   // line 3 of the person document behind UserListId.asset_id, or the user id itself when there is no id record, no person document or a blank line 3
    ///     pub delimiter: u8,           // 0x1f between two entries, none after the last
    /// }
    /// ```
    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct UserGetName1000Dto {
        _pad: [u8; 64],
    }

    impl UserGetName1000Dto {
        pub const MAX_IDS: usize = 1000;

        #[tracing::instrument(
            skip_all,
            fields(
                user = tracing::field::Empty,
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_get_name1000(
            axum::extract::State(state): axum::extract::State<super::commands::serve::AppState>,
            axum_extra::TypedHeader(axum_extra::headers::Authorization(bearer)): axum_extra::TypedHeader<axum_extra::headers::Authorization<axum_extra::headers::authorization::Bearer>>,
            mut multipart: axum::extract::Multipart,
        ) -> Result<axum::response::Response, (axum::http::StatusCode, &'static str)> {
            let span = tracing::Span::current();
            state.require(bearer.token(), &span, UserListId::MASK_USER_TYPE_MANAGEMENT | UserListId::MASK_USER_TYPE_STAFF, "only management and staff may read names").await?;
            let mut sent = None;
            while let Ok(Some(field)) = multipart.next_field().await {
                if field.name() == Some("file") {
                    let user_get_name1000_dto = match sent {
                        Some(user_get_name1000_dto) => user_get_name1000_dto,
                        None => {
                            span.record("status", 400).record("message", "no 'dto' field before the 'file' field");
                            return Err((axum::http::StatusCode::BAD_REQUEST, "no 'dto' field before the 'file' field"));
                        }
                    };
                    let text = field.bytes().await.map_err(|error| {
                        span.record("status", 400).record("message", tracing::field::display(&error));
                        (axum::http::StatusCode::BAD_REQUEST, "the 'file' part could not be read")
                    })?;
                    let names = Self::handle_get_name1000(state.database.as_ref(), &state.media_dir, user_get_name1000_dto, &text).await.map_err(|error| {
                        span.record("status", 422).record("message", error);
                        (axum::http::StatusCode::UNPROCESSABLE_ENTITY, error)
                    })?;
                    span.record("status", 200);
                    let mut response = axum::response::Response::new(axum::body::Body::from(names));
                    response.headers_mut().insert(axum::http::header::CONTENT_TYPE, axum::http::HeaderValue::from_static("text/plain; charset=utf-8"));
                    return Ok(response);
                }
                if field.name() == Some("dto") {
                    let bytes = field.bytes().await.map_err(|error| {
                        span.record("status", 400).record("message", tracing::field::display(&error));
                        (axum::http::StatusCode::BAD_REQUEST, "the 'dto' part could not be read")
                    })?;
                    if bytes.len() != std::mem::size_of::<UserGetName1000Dto>() {
                        span.record("status", 400).record("message", tracing::field::display(format_args!("PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride, got {}", bytes.len())));
                        return Err((axum::http::StatusCode::BAD_REQUEST, "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride"));
                    }
                    sent = Some(unsafe { std::ptr::read_unaligned(bytes.as_ptr() as *const UserGetName1000Dto) });
                }
            }
            span.record("status", 400).record("message", "no 'file' field in the form");
            Err((axum::http::StatusCode::BAD_REQUEST, "no 'file' field in the form"))
        }

        pub async fn handle_get_name1000(
            db_service: &impl super::db_service::DbService,
            media_dir: &str,
            user_get_name1000_dto: UserGetName1000Dto,
            text: &[u8],
        ) -> Result<axum::body::Bytes, &'static str> {
            let mut ids = [0u64; Self::MAX_IDS];
            let mut count = 0;
            for part in text.trim_ascii().split(|byte| *byte == b',') {
                if count == Self::MAX_IDS {
                    return Err("the file holds more than 1,000 ids");
                }
                ids[count] = std::str::from_utf8(part).map_err(|_| "a user id is not text")?.parse::<u64>().map_err(|_| "a user id is not a number")?;
                count += 1;
            }
            let mut answer = [0u8; Self::MAX_IDS * (UserListId::DISPLAY_NAME_BYTES + 1)];
            let mut written = 0;
            for chunk in ids[..count].chunks(8) {
                let mut wanted = [0u64; 8];
                wanted[..chunk.len()].copy_from_slice(chunk);
                let mut names = [[0u8; UserListId::DISPLAY_NAME_BYTES]; 8];
                let [n0, n1, n2, n3, n4, n5, n6, n7] = &mut names;
                let read = tokio::join!(
                    UserListId::display_name(db_service, media_dir, wanted[0], n0),
                    UserListId::display_name(db_service, media_dir, wanted[1], n1),
                    UserListId::display_name(db_service, media_dir, wanted[2], n2),
                    UserListId::display_name(db_service, media_dir, wanted[3], n3),
                    UserListId::display_name(db_service, media_dir, wanted[4], n4),
                    UserListId::display_name(db_service, media_dir, wanted[5], n5),
                    UserListId::display_name(db_service, media_dir, wanted[6], n6),
                    UserListId::display_name(db_service, media_dir, wanted[7], n7),
                );
                let lengths = [read.0, read.1, read.2, read.3, read.4, read.5, read.6, read.7];
                for slot in 0..chunk.len() {
                    let length = lengths[slot]?;
                    if written > 0 {
                        answer[written] = 0x1f;
                        written += 1;
                    }
                    answer[written..written + length].copy_from_slice(&names[slot][..length]);
                    written += length;
                }
            }
            Ok(axum::body::Bytes::copy_from_slice(&answer[..written]))
        }
    }

    /// the `file` part
    /// ```
    /// pub struct UserNameSearchFile<'a> {
    ///     pub typed: &'a str,   // the search text, words split by spaces and dashes
    /// }
    /// ```
    /// the answer is this entry repeated, once per user whose display name (as UserGetName1000Dto answers it) has, for each typed word, a word starting with it, ignoring case
    /// ```
    /// pub struct UserNameSearchAnswerEntry {
    ///     pub user_id: u64,    // as decimal text
    ///     pub delimiter: u8,   // b',' between two entries, none after the last
    /// }
    /// ```
    #[repr(C, align(64))]
    #[derive(Clone, Copy)]
    pub struct UserNameSearchDto {
        _pad: [u8; 64],
    }

    impl UserNameSearchDto {
        pub const MAX_IDS: usize = 1000;

        #[tracing::instrument(
            skip_all,
            fields(
                user = tracing::field::Empty,
                status = tracing::field::Empty,
                message = tracing::field::Empty,
            ),
        )]
        pub async fn endpoint_name_search(
            axum::extract::State(state): axum::extract::State<super::commands::serve::AppState>,
            axum_extra::TypedHeader(axum_extra::headers::Authorization(bearer)): axum_extra::TypedHeader<axum_extra::headers::Authorization<axum_extra::headers::authorization::Bearer>>,
            mut multipart: axum::extract::Multipart,
        ) -> Result<axum::response::Response, (axum::http::StatusCode, &'static str)> {
            let span = tracing::Span::current();
            state.require(bearer.token(), &span, UserListId::MASK_USER_TYPE_MANAGEMENT, "only management may search names").await?;
            let mut sent = None;
            while let Ok(Some(field)) = multipart.next_field().await {
                if field.name() == Some("file") {
                    let user_name_search_dto = match sent {
                        Some(user_name_search_dto) => user_name_search_dto,
                        None => {
                            span.record("status", 400).record("message", "no 'dto' field before the 'file' field");
                            return Err((axum::http::StatusCode::BAD_REQUEST, "no 'dto' field before the 'file' field"));
                        }
                    };
                    let text = field.bytes().await.map_err(|error| {
                        span.record("status", 400).record("message", tracing::field::display(&error));
                        (axum::http::StatusCode::BAD_REQUEST, "the 'file' part could not be read")
                    })?;
                    let answer = Self::handle_name_search(state.database.as_ref(), &state.media_dir, user_name_search_dto, &text).await.map_err(|error| {
                        span.record("status", 422).record("message", error);
                        (axum::http::StatusCode::UNPROCESSABLE_ENTITY, error)
                    })?;
                    span.record("status", 200);
                    return Ok(axum::response::Response::new(axum::body::Body::from(answer)));
                }
                if field.name() == Some("dto") {
                    let bytes = field.bytes().await.map_err(|error| {
                        span.record("status", 400).record("message", tracing::field::display(&error));
                        (axum::http::StatusCode::BAD_REQUEST, "the 'dto' part could not be read")
                    })?;
                    if bytes.len() != std::mem::size_of::<UserNameSearchDto>() {
                        span.record("status", 400).record("message", tracing::field::display(format_args!("PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride, got {}", bytes.len())));
                        return Err((axum::http::StatusCode::BAD_REQUEST, "PAYLOAD_SIZE_MISMATCH: Expected exact 64 byte stride"));
                    }
                    sent = Some(unsafe { std::ptr::read_unaligned(bytes.as_ptr() as *const UserNameSearchDto) });
                }
            }
            span.record("status", 400).record("message", "no 'file' field in the form");
            Err((axum::http::StatusCode::BAD_REQUEST, "no 'file' field in the form"))
        }

        pub async fn handle_name_search(
            db_service: &impl super::db_service::DbService,
            media_dir: &str,
            user_name_search_dto: UserNameSearchDto,
            text: &[u8],
        ) -> Result<axum::body::Bytes, &'static str> {
            let query = text.trim_ascii();
            if query.is_empty() {
                return Err("the search text is empty");
            }
            let mut found: [std::mem::MaybeUninit<UserListId>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let count = db_service.filter1000(super::super::kind::KIND_USER_LIST_ID, |_: &UserListId| true, &mut found).await?;
            if count == Self::MAX_IDS {
                return Err("a read of 1,000 people is cut short");
            }
            let users = unsafe { std::slice::from_raw_parts(found.as_ptr() as *const UserListId, count) };
            let mut answer = [0u8; 21_000];
            let mut unwritten = &mut answer[..];
            let mut first = true;
            for chunk in users.chunks(8) {
                let mut ids = [0u64; 8];
                for (slot, user) in chunk.iter().enumerate() {
                    ids[slot] = user.id;
                }
                let mut names = [[0u8; UserListId::DISPLAY_NAME_BYTES]; 8];
                let [n0, n1, n2, n3, n4, n5, n6, n7] = &mut names;
                let read = tokio::join!(
                    UserListId::display_name(db_service, media_dir, ids[0], n0),
                    UserListId::display_name(db_service, media_dir, ids[1], n1),
                    UserListId::display_name(db_service, media_dir, ids[2], n2),
                    UserListId::display_name(db_service, media_dir, ids[3], n3),
                    UserListId::display_name(db_service, media_dir, ids[4], n4),
                    UserListId::display_name(db_service, media_dir, ids[5], n5),
                    UserListId::display_name(db_service, media_dir, ids[6], n6),
                    UserListId::display_name(db_service, media_dir, ids[7], n7),
                );
                let lengths = [read.0, read.1, read.2, read.3, read.4, read.5, read.6, read.7];
                for slot in 0..chunk.len() {
                    let name = &names[slot][..lengths[slot]?];
                    let matches = query
                        .split(|byte| *byte == b' ' || *byte == b'-')
                        .filter(|typed| !typed.is_empty())
                        .all(|typed| name.split(|byte| *byte == b' ' || *byte == b'-').any(|word| word.len() >= typed.len() && word[..typed.len()].eq_ignore_ascii_case(typed)));
                    if matches {
                        std::io::Write::write_fmt(&mut unwritten, format_args!("{}{}", if first { "" } else { "," }, ids[slot])).map_err(|_| "the answer is longer than 21,000 bytes")?;
                        first = false;
                    }
                }
            }
            let written = 21_000 - unwritten.len();
            Ok(axum::body::Bytes::copy_from_slice(&answer[..written]))
        }
    }
}

pub mod solver_service {
    /// A part of the day, as one bit of a day's five.
    pub const MORNING: u64 = 1 << 0;
    pub const LUNCH: u64 = 1 << 1;
    pub const TEA: u64 = 1 << 2;
    pub const EVENING: u64 = 1 << 3;
    pub const NIGHT: u64 = 1 << 4;

    /// A day, as the number of bits its five parts are shifted by.
    pub const MONDAY: u64 = 0;
    pub const TUESDAY: u64 = 5;
    pub const WEDNESDAY: u64 = 10;
    pub const THURSDAY: u64 = 15;
    pub const FRIDAY: u64 = 20;
    pub const SATURDAY: u64 = 25;
    pub const SUNDAY: u64 = 30;

    #[derive(Debug)]
    pub struct Staff {
        /// The user id in the care data.
        pub id: u64,
        /// The parts of the week worked, one bit each: the parts of a day, shifted by the day.
        pub availability: u64,
        /// How long a break lasts, in minutes. 0 = none.
        pub break_mins: u16,
        /// The most minutes of work in one stretch before a break is required. 0 = none.
        pub break_required_after_mins: u16,
        /// How the carer travels: 0 public transport, 1 car, 2 scooter, 3 bike.
        pub transport: u8,
        /// The carer's gender: 0 female, 1 male.
        pub gender: u8,
    }

    #[derive(Debug)]
    pub struct Staffs {
        pub ambi: Staff,
        pub ari: Staff,
        pub bat: Staff,
        pub chid: Staff,
        pub dewa: Staff,
        pub dian: Staff,
        pub lyn: Staff,
        pub emma: Staff,
        pub freya: Staff,
        pub flor: Staff,
        pub gab: Staff,
        pub tina: Staff,
        pub lins: Staff,
        pub lisa: Staff,
        pub sura: Staff,
        pub vict: Staff,
        pub manj: Staff,
    }

    pub const STAFFS: Staffs = Staffs {
        ambi: Staff {
            id: 5,
            availability: 0,
            /// a 30 minute break
            break_mins: 30,
            /// after 6 hours of work in one stretch
            break_required_after_mins: 360,
            /// public transport
            transport: 0,
            /// female
            gender: 0,
        },
        ari: Staff {
            id: 6,
            availability: (MORNING | LUNCH | TEA | EVENING | NIGHT) << TUESDAY
                | (MORNING | LUNCH | TEA | EVENING | NIGHT) << WEDNESDAY
                | (MORNING | LUNCH | TEA | EVENING | NIGHT) << THURSDAY
                | (MORNING | LUNCH | TEA | EVENING | NIGHT) << FRIDAY
                | (MORNING | LUNCH | TEA | EVENING | NIGHT) << SATURDAY
                | (MORNING | LUNCH | TEA | EVENING | NIGHT) << SUNDAY,
            /// a 30 minute break
            break_mins: 30,
            /// after 6 hours of work in one stretch
            break_required_after_mins: 360,
            /// public transport
            transport: 0,
            /// female
            gender: 0,
        },
        bat: Staff {
            id: 7,
            availability: (MORNING | LUNCH | TEA | EVENING) << MONDAY
                | (MORNING | LUNCH | TEA | EVENING) << TUESDAY
                | (MORNING | LUNCH | TEA | EVENING) << WEDNESDAY
                | (MORNING | LUNCH | TEA | EVENING) << THURSDAY
                | (MORNING | LUNCH | TEA | EVENING) << FRIDAY
                | (MORNING | LUNCH | TEA | EVENING) << SATURDAY
                | (MORNING | LUNCH | TEA | EVENING) << SUNDAY,
            /// a 60 minute break
            break_mins: 60,
            /// after 6 hours of work in one stretch
            break_required_after_mins: 360,
            /// car
            transport: 1,
            /// female
            gender: 0,
        },
        chid: Staff {
            id: 8,
            availability: 0,
            /// none
            break_mins: 0,
            /// none
            break_required_after_mins: 0,
            /// public transport
            transport: 0,
            /// female
            gender: 0,
        },
        dewa: Staff {
            id: 9,
            availability: 0,
            /// a 30 minute break
            break_mins: 30,
            /// after 6 hours of work in one stretch
            break_required_after_mins: 360,
            /// public transport
            transport: 0,
            /// female
            gender: 0,
        },
        dian: Staff {
            id: 10,
            availability: 0,
            /// a 60 minute break
            break_mins: 60,
            /// after 6 hours of work in one stretch
            break_required_after_mins: 360,
            /// car
            transport: 1,
            /// female
            gender: 0,
        },
        lyn: Staff {
            id: 11,
            availability: (MORNING | LUNCH | TEA | EVENING) << MONDAY
                | (MORNING | LUNCH | TEA | EVENING) << TUESDAY
                | (MORNING | LUNCH | TEA | EVENING) << WEDNESDAY
                | (MORNING | LUNCH | TEA | EVENING) << THURSDAY
                | (MORNING | LUNCH | TEA | EVENING) << FRIDAY
                | (MORNING | LUNCH | TEA | EVENING) << SUNDAY,
            /// a 60 minute break
            break_mins: 60,
            /// after 6 hours of work in one stretch
            break_required_after_mins: 360,
            /// car
            transport: 1,
            /// female
            gender: 0,
        },
        emma: Staff {
            id: 12,
            availability: 0,
            /// none
            break_mins: 0,
            /// none
            break_required_after_mins: 0,
            /// public transport
            transport: 0,
            /// female
            gender: 0,
        },
        freya: Staff {
            id: 13,
            availability: (MORNING | LUNCH | TEA | EVENING) << MONDAY
                | (MORNING | LUNCH | TEA | EVENING) << WEDNESDAY
                | (MORNING | LUNCH | TEA | EVENING) << THURSDAY
                | (MORNING | LUNCH | TEA | EVENING) << FRIDAY
                | (MORNING | LUNCH | TEA | EVENING) << SATURDAY
                | (MORNING | LUNCH | TEA | EVENING) << SUNDAY,
            /// a 60 minute break
            break_mins: 60,
            /// after 6 hours of work in one stretch
            break_required_after_mins: 360,
            /// car
            transport: 1,
            /// female
            gender: 0,
        },
        flor: Staff {
            id: 14,
            availability: 0,
            /// a 30 minute break
            break_mins: 30,
            /// after 6 hours of work in one stretch
            break_required_after_mins: 360,
            /// public transport
            transport: 0,
            /// female
            gender: 0,
        },
        gab: Staff {
            id: 15,
            availability: (MORNING | LUNCH | TEA | EVENING | NIGHT) << MONDAY
                | (MORNING | LUNCH | TEA | EVENING | NIGHT) << TUESDAY
                | (MORNING | LUNCH | TEA | EVENING | NIGHT) << THURSDAY
                | (MORNING | LUNCH | TEA | EVENING | NIGHT) << FRIDAY
                | (MORNING | LUNCH | TEA | EVENING | NIGHT) << SATURDAY
                | (MORNING | LUNCH | TEA | EVENING | NIGHT) << SUNDAY,
            /// a 30 minute break
            break_mins: 30,
            /// after 6 hours of work in one stretch
            break_required_after_mins: 360,
            /// public transport
            transport: 0,
            /// female
            gender: 0,
        },
        tina: Staff {
            id: 16,
            availability: (MORNING | LUNCH | TEA | EVENING | NIGHT) << MONDAY
                | (MORNING | LUNCH | TEA | EVENING | NIGHT) << TUESDAY
                | (MORNING | LUNCH | TEA | EVENING | NIGHT) << WEDNESDAY
                | (MORNING | LUNCH | TEA | EVENING | NIGHT) << FRIDAY
                | (MORNING | LUNCH | TEA | EVENING | NIGHT) << SATURDAY
                | (MORNING | LUNCH | TEA | EVENING | NIGHT) << SUNDAY,
            /// a 30 minute break
            break_mins: 30,
            /// after 6 hours of work in one stretch
            break_required_after_mins: 360,
            /// public transport
            transport: 0,
            /// female
            gender: 0,
        },
        lins: Staff {
            id: 17,
            availability: 0,
            /// a 60 minute break
            break_mins: 60,
            /// after 6 hours of work in one stretch
            break_required_after_mins: 360,
            /// car
            transport: 1,
            /// female
            gender: 0,
        },
        lisa: Staff {
            id: 18,
            availability: (MORNING | LUNCH | TEA | EVENING | NIGHT) << TUESDAY
                | (MORNING | LUNCH | TEA | EVENING | NIGHT) << WEDNESDAY
                | (MORNING | LUNCH | TEA | EVENING | NIGHT) << THURSDAY
                | (MORNING | LUNCH | TEA | EVENING | NIGHT) << FRIDAY
                | (MORNING | LUNCH | TEA | EVENING | NIGHT) << SATURDAY
                | (MORNING | LUNCH | TEA | EVENING | NIGHT) << SUNDAY,
            /// a 30 minute break
            break_mins: 30,
            /// after 6 hours of work in one stretch
            break_required_after_mins: 360,
            /// public transport
            transport: 0,
            /// female
            gender: 0,
        },
        sura: Staff {
            id: 19,
            availability: (MORNING | LUNCH | TEA | EVENING | NIGHT) << MONDAY
                | (MORNING | LUNCH | TEA | EVENING | NIGHT) << TUESDAY
                | (MORNING | LUNCH | TEA | EVENING | NIGHT) << WEDNESDAY
                | (MORNING | LUNCH | TEA | EVENING | NIGHT) << FRIDAY
                | (MORNING | LUNCH | TEA | EVENING | NIGHT) << SATURDAY
                | (MORNING | LUNCH | TEA | EVENING | NIGHT) << SUNDAY,
            /// a 30 minute break
            break_mins: 30,
            /// after 6 hours of work in one stretch
            break_required_after_mins: 360,
            /// public transport
            transport: 0,
            /// female
            gender: 0,
        },
        vict: Staff {
            id: 20,
            availability: 0,
            /// a 30 minute break
            break_mins: 30,
            /// after 6 hours of work in one stretch
            break_required_after_mins: 360,
            /// public transport
            transport: 0,
            /// female
            gender: 0,
        },
        manj: Staff {
            id: 22,
            availability: 0,
            /// a 60 minute break
            break_mins: 60,
            /// after 6 hours of work in one stretch
            break_required_after_mins: 360,
            /// car
            transport: 1,
            /// female
            gender: 0,
        },
    };

    #[derive(Debug)]
    pub struct Slot {
        /// The slot's id in the care data.
        pub id: u64,
        /// The day and the part of the day as one number, day x 5 + part: 0 to 4 are Monday morning, lunch, tea, evening, night; 5 to 9 Tuesday; up to 30 to 34 Sunday.
        pub availability: u8,
        /// The ideal start time to aim for, in minutes from midnight. 0 = none.
        pub ideal_start: u16,
        /// The earliest the visit can start without notifying the service user, in minutes from midnight.
        pub earliest_start: u16,
        /// The latest the visit can start without notifying the service user, in minutes from midnight.
        pub latest_start: u16,
        /// How long the visit lasts, in minutes.
        pub duration_mins: u16,
        /// The earliest the visit can be moved to with the service user's permission, in minutes from midnight. 0 = none.
        pub permissioned_from: u16,
        /// The latest the visit can be moved to with the service user's permission, in minutes from midnight. 0 = none.
        pub permissioned_to: u16,
        /// How critical cover is, from 1 (bad but recoverable) to 10 (irreversible damage).
        pub weight: u8,
        /// The most minutes a carer may arrive late.
        pub max_late_mins: u8,
        /// The most minutes a carer may leave early. 0 = not at all.
        pub max_early_leave_min: u8,
        /// How many carers may leave early.
        pub staffs_early_leave_count: u8,
        /// How many carers the visit needs at the same time.
        pub staffs_required: u8,
        /// The carer's gender the visit asks for: 0 female, 1 male.
        pub gender: u8,
    }

    #[derive(Debug)]
    pub struct ServiceUser {
        /// The user id in the care data.
        pub id: u64,
        /// The most different carers that may visit in one day. 0 = no limit.
        pub distinct_staff_per_day: u8,
        /// The most of this service user's visits one carer may do in a day. 0 = no limit.
        pub staff_call_per_day: u8,
        /// The visits of the week.
        pub slots: &'static [Slot],
    }

    impl ServiceUser {
        /// The id of this service user's slot on that day and part of the day, as the day and part consts name them.
        pub const fn slot(&self, day: u64, part: u64) -> u64 {
            let availability = (day + part.trailing_zeros() as u64) as u8;
            let mut index = 0;
            while index < self.slots.len() {
                if self.slots[index].availability == availability {
                    return self.slots[index].id;
                }
                index += 1;
            }
            panic!("the service user has no slot on that day and part")
        }
    }

    #[derive(Debug)]
    pub struct ServiceUsers {
        pub chan: ServiceUser,
        pub gat: ServiceUser,
        pub gal: ServiceUser,
        pub jed: ServiceUser,
        pub jota: ServiceUser,
        pub jen: ServiceUser,
        pub julliet: ServiceUser,
        pub joy: ServiceUser,
        pub kay: ServiceUser,
        pub mana: ServiceUser,
        pub ray: ServiceUser,
        pub rhia: ServiceUser,
        pub sara: ServiceUser,
        pub wade: ServiceUser,
        pub evel: ServiceUser,
        pub kevi: ServiceUser,
        pub rama: ServiceUser,
        pub molly: ServiceUser,
        pub mays: ServiceUser,
    }

    pub const SERVICE_USERS: ServiceUsers = ServiceUsers {
        chan: ServiceUser {
            id: 24,
            /// at most 4 different carers in one day
            distinct_staff_per_day: 4,
            /// no limit
            staff_call_per_day: 0,
            slots: &[
                /// Monday morning, starts 08:00 to 10:00, 6 hours, one carer, ideal start 08:00, with permission 08:00 to 10:30
                Slot { id: 711, availability: 0, ideal_start: 480, earliest_start: 480, latest_start: 600, duration_mins: 360, permissioned_from: 480, permissioned_to: 630, weight: 7, max_late_mins: 60, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Monday lunch, starts 13:00 to 14:30, 6 hours 30 minutes, one carer
                Slot { id: 712, availability: 1, ideal_start: 0, earliest_start: 780, latest_start: 870, duration_mins: 390, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 60, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Tuesday morning, starts 08:00, 5 hours, one carer
                Slot { id: 716, availability: 5, ideal_start: 0, earliest_start: 480, latest_start: 480, duration_mins: 300, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Tuesday lunch, starts 13:00, 6 hours 30 minutes, one carer
                Slot { id: 717, availability: 6, ideal_start: 0, earliest_start: 780, latest_start: 780, duration_mins: 390, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Wednesday morning, starts 08:00, 5 hours, one carer
                Slot { id: 721, availability: 10, ideal_start: 0, earliest_start: 480, latest_start: 480, duration_mins: 300, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Wednesday lunch, starts 13:00, 6 hours 30 minutes, one carer
                Slot { id: 722, availability: 11, ideal_start: 0, earliest_start: 780, latest_start: 780, duration_mins: 390, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Thursday morning, starts 08:00, 5 hours, one carer
                Slot { id: 726, availability: 15, ideal_start: 0, earliest_start: 480, latest_start: 480, duration_mins: 300, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Thursday lunch, starts 13:00, 6 hours 30 minutes, one carer
                Slot { id: 727, availability: 16, ideal_start: 0, earliest_start: 780, latest_start: 780, duration_mins: 390, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Friday morning, starts 08:00, 5 hours, one carer
                Slot { id: 731, availability: 20, ideal_start: 0, earliest_start: 480, latest_start: 480, duration_mins: 300, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Friday lunch, starts 13:00, 6 hours 30 minutes, one carer
                Slot { id: 732, availability: 21, ideal_start: 0, earliest_start: 780, latest_start: 780, duration_mins: 390, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Saturday morning, starts 08:00, 5 hours, one carer
                Slot { id: 736, availability: 25, ideal_start: 0, earliest_start: 480, latest_start: 480, duration_mins: 300, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Saturday lunch, starts 13:00, 6 hours 30 minutes, one carer
                Slot { id: 737, availability: 26, ideal_start: 0, earliest_start: 780, latest_start: 780, duration_mins: 390, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Sunday morning, starts 08:00, 5 hours, one carer
                Slot { id: 741, availability: 30, ideal_start: 0, earliest_start: 480, latest_start: 480, duration_mins: 300, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Sunday lunch, starts 13:00, 6 hours 30 minutes, one carer
                Slot { id: 742, availability: 31, ideal_start: 0, earliest_start: 780, latest_start: 780, duration_mins: 390, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
            ],
        },
        gat: ServiceUser {
            id: 25,
            /// no limit
            distinct_staff_per_day: 0,
            /// no limit
            staff_call_per_day: 0,
            slots: &[
                /// Monday lunch, starts 11:45 to 12:30, 30 minutes, one carer, ideal start 12:00, with permission 11:30 to 12:30
                Slot { id: 572, availability: 1, ideal_start: 720, earliest_start: 705, latest_start: 750, duration_mins: 30, permissioned_from: 690, permissioned_to: 750, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Tuesday lunch, starts 11:45 to 12:30, 30 minutes, one carer, ideal start 12:00, with permission 11:30 to 12:30
                Slot { id: 577, availability: 6, ideal_start: 720, earliest_start: 705, latest_start: 750, duration_mins: 30, permissioned_from: 690, permissioned_to: 750, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Wednesday lunch, starts 11:45 to 12:30, 30 minutes, one carer, ideal start 12:00, with permission 11:30 to 12:30
                Slot { id: 582, availability: 11, ideal_start: 720, earliest_start: 705, latest_start: 750, duration_mins: 30, permissioned_from: 690, permissioned_to: 750, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Thursday lunch, starts 11:45 to 12:30, 30 minutes, one carer, ideal start 12:00, with permission 11:30 to 12:30
                Slot { id: 587, availability: 16, ideal_start: 720, earliest_start: 705, latest_start: 750, duration_mins: 30, permissioned_from: 690, permissioned_to: 750, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Friday lunch, starts 11:45 to 12:30, 30 minutes, one carer, ideal start 12:00, with permission 11:30 to 12:30
                Slot { id: 592, availability: 21, ideal_start: 720, earliest_start: 705, latest_start: 750, duration_mins: 30, permissioned_from: 690, permissioned_to: 750, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
            ],
        },
        gal: ServiceUser {
            id: 26,
            /// no limit
            distinct_staff_per_day: 0,
            /// no limit
            staff_call_per_day: 0,
            slots: &[
                /// Monday morning, starts 09:00 to 11:00, 30 minutes, one carer
                Slot { id: 431, availability: 0, ideal_start: 0, earliest_start: 540, latest_start: 660, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Monday tea, starts 16:30 to 17:30, 30 minutes, one carer
                Slot { id: 433, availability: 2, ideal_start: 0, earliest_start: 990, latest_start: 1050, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Tuesday morning, starts 10:52, 30 minutes, one carer
                Slot { id: 436, availability: 5, ideal_start: 0, earliest_start: 652, latest_start: 652, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Tuesday tea, starts 16:38, 30 minutes, one carer
                Slot { id: 438, availability: 7, ideal_start: 0, earliest_start: 998, latest_start: 998, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Wednesday morning, starts 09:00 to 11:00, 30 minutes, one carer
                Slot { id: 441, availability: 10, ideal_start: 0, earliest_start: 540, latest_start: 660, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Wednesday tea, starts 16:30 to 17:30, 30 minutes, one carer
                Slot { id: 443, availability: 12, ideal_start: 0, earliest_start: 990, latest_start: 1050, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Thursday morning, starts 09:00 to 11:00, 30 minutes, one carer
                Slot { id: 446, availability: 15, ideal_start: 0, earliest_start: 540, latest_start: 660, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Thursday tea, starts 16:30 to 17:30, 30 minutes, one carer
                Slot { id: 448, availability: 17, ideal_start: 0, earliest_start: 990, latest_start: 1050, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Friday morning, starts 09:00 to 11:00, 30 minutes, one carer
                Slot { id: 451, availability: 20, ideal_start: 0, earliest_start: 540, latest_start: 660, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Friday tea, starts 16:30 to 17:30, 30 minutes, one carer
                Slot { id: 453, availability: 22, ideal_start: 0, earliest_start: 990, latest_start: 1050, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Saturday morning, starts 09:00 to 11:00, 30 minutes, one carer
                Slot { id: 456, availability: 25, ideal_start: 0, earliest_start: 540, latest_start: 660, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Saturday tea, starts 16:30 to 17:30, 30 minutes, one carer
                Slot { id: 458, availability: 27, ideal_start: 0, earliest_start: 990, latest_start: 1050, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Sunday morning, starts 09:00 to 11:00, 30 minutes, one carer
                Slot { id: 461, availability: 30, ideal_start: 0, earliest_start: 540, latest_start: 660, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Sunday tea, starts 16:30 to 17:30, 30 minutes, one carer
                Slot { id: 463, availability: 32, ideal_start: 0, earliest_start: 990, latest_start: 1050, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
            ],
        },
        jed: ServiceUser {
            id: 27,
            /// no limit
            distinct_staff_per_day: 0,
            /// no limit
            staff_call_per_day: 0,
            slots: &[
                /// Monday morning, starts 09:00 to 09:45, 45 minutes, two carers, ideal start 09:30, with permission 08:45 to 09:55
                Slot { id: 116, availability: 0, ideal_start: 570, earliest_start: 540, latest_start: 585, duration_mins: 45, permissioned_from: 525, permissioned_to: 595, weight: 8, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Monday lunch, starts 12:00 to 12:45, 30 minutes, two carers, ideal start 12:30, with permission until 13:00
                Slot { id: 117, availability: 1, ideal_start: 750, earliest_start: 720, latest_start: 765, duration_mins: 30, permissioned_from: 0, permissioned_to: 780, weight: 5, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Monday tea, starts 15:30 to 16:30, 30 minutes, two carers
                Slot { id: 118, availability: 2, ideal_start: 0, earliest_start: 930, latest_start: 990, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Monday evening, starts 18:30 to 19:30, 30 minutes, two carers
                Slot { id: 119, availability: 3, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Tuesday morning, starts 09:00 to 09:45, 45 minutes, two carers, ideal start 09:30, with permission 08:45 to 09:55
                Slot { id: 121, availability: 5, ideal_start: 570, earliest_start: 540, latest_start: 585, duration_mins: 45, permissioned_from: 525, permissioned_to: 595, weight: 8, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Tuesday lunch, starts 12:00 to 12:45, 30 minutes, two carers, ideal start 12:30, with permission until 13:00
                Slot { id: 122, availability: 6, ideal_start: 750, earliest_start: 720, latest_start: 765, duration_mins: 30, permissioned_from: 0, permissioned_to: 780, weight: 5, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Tuesday tea, starts 15:30 to 16:30, 30 minutes, two carers
                Slot { id: 123, availability: 7, ideal_start: 0, earliest_start: 930, latest_start: 990, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Tuesday evening, starts 19:30, 30 minutes, two carers
                Slot { id: 124, availability: 8, ideal_start: 0, earliest_start: 1170, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Wednesday morning, starts 09:00 to 09:45, 45 minutes, two carers, ideal start 09:30, with permission 08:45 to 09:55
                Slot { id: 126, availability: 10, ideal_start: 570, earliest_start: 540, latest_start: 585, duration_mins: 45, permissioned_from: 525, permissioned_to: 595, weight: 8, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Wednesday lunch, starts 12:00 to 12:45, 30 minutes, two carers, ideal start 12:30, with permission until 13:00
                Slot { id: 127, availability: 11, ideal_start: 750, earliest_start: 720, latest_start: 765, duration_mins: 30, permissioned_from: 0, permissioned_to: 780, weight: 5, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Wednesday tea, starts 15:30 to 16:30, 30 minutes, two carers
                Slot { id: 128, availability: 12, ideal_start: 0, earliest_start: 930, latest_start: 990, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Wednesday evening, starts 18:30 to 19:30, 30 minutes, two carers
                Slot { id: 129, availability: 13, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Thursday morning, starts 09:00 to 09:45, 45 minutes, two carers, ideal start 09:30, with permission 08:45 to 09:55
                Slot { id: 131, availability: 15, ideal_start: 570, earliest_start: 540, latest_start: 585, duration_mins: 45, permissioned_from: 525, permissioned_to: 595, weight: 8, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Thursday lunch, starts 12:00 to 12:45, 30 minutes, two carers, ideal start 12:30, with permission until 13:00
                Slot { id: 132, availability: 16, ideal_start: 750, earliest_start: 720, latest_start: 765, duration_mins: 30, permissioned_from: 0, permissioned_to: 780, weight: 5, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Thursday tea, starts 15:30 to 16:30, 30 minutes, two carers
                Slot { id: 133, availability: 17, ideal_start: 0, earliest_start: 930, latest_start: 990, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Thursday evening, starts 18:30 to 19:30, 30 minutes, two carers
                Slot { id: 134, availability: 18, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Friday morning, starts 09:00 to 09:45, 45 minutes, two carers, ideal start 09:30, with permission 08:45 to 09:55
                Slot { id: 136, availability: 20, ideal_start: 570, earliest_start: 540, latest_start: 585, duration_mins: 45, permissioned_from: 525, permissioned_to: 595, weight: 8, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Friday lunch, starts 12:00 to 12:45, 30 minutes, two carers, ideal start 12:30, with permission until 13:00
                Slot { id: 137, availability: 21, ideal_start: 750, earliest_start: 720, latest_start: 765, duration_mins: 30, permissioned_from: 0, permissioned_to: 780, weight: 5, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Friday tea, starts 15:30 to 16:30, 30 minutes, two carers
                Slot { id: 138, availability: 22, ideal_start: 0, earliest_start: 930, latest_start: 990, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Friday evening, starts 18:30 to 19:30, 30 minutes, two carers
                Slot { id: 139, availability: 23, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Saturday morning, starts 09:00 to 09:45, 45 minutes, two carers, ideal start 09:30, with permission 08:45 to 09:55
                Slot { id: 141, availability: 25, ideal_start: 570, earliest_start: 540, latest_start: 585, duration_mins: 45, permissioned_from: 525, permissioned_to: 595, weight: 8, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Saturday lunch, starts 12:00 to 12:45, 30 minutes, two carers, ideal start 12:30, with permission until 13:00
                Slot { id: 142, availability: 26, ideal_start: 750, earliest_start: 720, latest_start: 765, duration_mins: 30, permissioned_from: 0, permissioned_to: 780, weight: 5, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Saturday tea, starts 15:30 to 16:30, 30 minutes, two carers
                Slot { id: 143, availability: 27, ideal_start: 0, earliest_start: 930, latest_start: 990, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Saturday evening, starts 18:30 to 19:30, 30 minutes, two carers
                Slot { id: 144, availability: 28, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Sunday morning, starts 09:00 to 09:45, 45 minutes, two carers, ideal start 09:30, with permission 08:45 to 09:55
                Slot { id: 146, availability: 30, ideal_start: 570, earliest_start: 540, latest_start: 585, duration_mins: 45, permissioned_from: 525, permissioned_to: 595, weight: 8, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Sunday lunch, starts 12:00 to 12:45, 30 minutes, two carers, ideal start 12:30, with permission until 13:00
                Slot { id: 147, availability: 31, ideal_start: 750, earliest_start: 720, latest_start: 765, duration_mins: 30, permissioned_from: 0, permissioned_to: 780, weight: 5, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Sunday tea, starts 15:30 to 16:30, 30 minutes, two carers
                Slot { id: 148, availability: 32, ideal_start: 0, earliest_start: 930, latest_start: 990, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Sunday evening, starts 18:30 to 19:30, 30 minutes, two carers
                Slot { id: 149, availability: 33, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
            ],
        },
        jota: ServiceUser {
            id: 28,
            /// no limit
            distinct_staff_per_day: 0,
            /// no limit
            staff_call_per_day: 0,
            slots: &[
                /// Monday morning, starts 09:00 to 10:30, 1 hour, one carer, with permission 08:45 to 10:45
                Slot { id: 221, availability: 0, ideal_start: 0, earliest_start: 540, latest_start: 630, duration_mins: 60, permissioned_from: 525, permissioned_to: 645, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Tuesday morning, starts 09:00 to 10:30, 1 hour, one carer, with permission 08:45 to 10:45
                Slot { id: 226, availability: 5, ideal_start: 0, earliest_start: 540, latest_start: 630, duration_mins: 60, permissioned_from: 525, permissioned_to: 645, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Wednesday morning, starts 09:00 to 10:30, 1 hour, one carer, with permission 08:45 to 10:45
                Slot { id: 231, availability: 10, ideal_start: 0, earliest_start: 540, latest_start: 630, duration_mins: 60, permissioned_from: 525, permissioned_to: 645, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Thursday morning, starts 09:00 to 10:30, 1 hour, one carer, with permission 08:45 to 10:45
                Slot { id: 236, availability: 15, ideal_start: 0, earliest_start: 540, latest_start: 630, duration_mins: 60, permissioned_from: 525, permissioned_to: 645, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Friday morning, starts 09:00 to 10:30, 1 hour, one carer, with permission 08:45 to 10:45
                Slot { id: 241, availability: 20, ideal_start: 0, earliest_start: 540, latest_start: 630, duration_mins: 60, permissioned_from: 525, permissioned_to: 645, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Saturday morning, starts 09:00 to 10:30, 1 hour, one carer, with permission 08:45 to 10:45
                Slot { id: 246, availability: 25, ideal_start: 0, earliest_start: 540, latest_start: 630, duration_mins: 60, permissioned_from: 525, permissioned_to: 645, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Sunday morning, starts 09:00 to 10:30, 1 hour, one carer, with permission 08:45 to 10:45
                Slot { id: 251, availability: 30, ideal_start: 0, earliest_start: 540, latest_start: 630, duration_mins: 60, permissioned_from: 525, permissioned_to: 645, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
            ],
        },
        jen: ServiceUser {
            id: 29,
            /// no limit
            distinct_staff_per_day: 0,
            /// no limit
            staff_call_per_day: 0,
            slots: &[
                /// Monday morning, starts 09:00 to 10:30, 45 minutes, two carers
                Slot { id: 396, availability: 0, ideal_start: 0, earliest_start: 540, latest_start: 630, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Monday lunch, starts 14:00 to 15:30, 30 minutes, two carers
                Slot { id: 397, availability: 1, ideal_start: 0, earliest_start: 840, latest_start: 930, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Monday evening, starts 17:30 to 19:30, 30 minutes, two carers
                Slot { id: 399, availability: 3, ideal_start: 0, earliest_start: 1050, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Tuesday morning, starts 09:45, 45 minutes, two carers
                Slot { id: 401, availability: 5, ideal_start: 0, earliest_start: 585, latest_start: 585, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Tuesday lunch, starts 14:15, 30 minutes, two carers
                Slot { id: 402, availability: 6, ideal_start: 0, earliest_start: 855, latest_start: 855, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Tuesday evening, starts 17:30 to 19:30, 30 minutes, two carers
                Slot { id: 404, availability: 8, ideal_start: 0, earliest_start: 1050, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Wednesday morning, starts 09:00 to 10:30, 45 minutes, two carers
                Slot { id: 406, availability: 10, ideal_start: 0, earliest_start: 540, latest_start: 630, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Wednesday lunch, starts 14:00 to 15:30, 30 minutes, two carers
                Slot { id: 407, availability: 11, ideal_start: 0, earliest_start: 840, latest_start: 930, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Wednesday evening, starts 17:30 to 19:30, 30 minutes, two carers
                Slot { id: 409, availability: 13, ideal_start: 0, earliest_start: 1050, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Thursday morning, starts 09:00 to 10:30, 45 minutes, two carers
                Slot { id: 411, availability: 15, ideal_start: 0, earliest_start: 540, latest_start: 630, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Thursday lunch, starts 14:00 to 15:30, 30 minutes, two carers
                Slot { id: 412, availability: 16, ideal_start: 0, earliest_start: 840, latest_start: 930, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Thursday evening, starts 17:30 to 19:30, 30 minutes, two carers
                Slot { id: 414, availability: 18, ideal_start: 0, earliest_start: 1050, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Friday morning, starts 09:00 to 10:30, 45 minutes, two carers
                Slot { id: 416, availability: 20, ideal_start: 0, earliest_start: 540, latest_start: 630, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Friday lunch, starts 14:00 to 15:30, 30 minutes, two carers
                Slot { id: 417, availability: 21, ideal_start: 0, earliest_start: 840, latest_start: 930, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Friday evening, starts 17:30 to 19:30, 30 minutes, two carers
                Slot { id: 419, availability: 23, ideal_start: 0, earliest_start: 1050, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Saturday morning, starts 09:00 to 10:30, 45 minutes, two carers
                Slot { id: 421, availability: 25, ideal_start: 0, earliest_start: 540, latest_start: 630, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Saturday lunch, starts 14:00 to 15:30, 30 minutes, two carers
                Slot { id: 422, availability: 26, ideal_start: 0, earliest_start: 840, latest_start: 930, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Saturday evening, starts 17:30 to 19:30, 30 minutes, two carers
                Slot { id: 424, availability: 28, ideal_start: 0, earliest_start: 1050, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Sunday morning, starts 09:00 to 10:30, 45 minutes, two carers
                Slot { id: 426, availability: 30, ideal_start: 0, earliest_start: 540, latest_start: 630, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Sunday lunch, starts 14:00 to 15:30, 30 minutes, two carers
                Slot { id: 427, availability: 31, ideal_start: 0, earliest_start: 840, latest_start: 930, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Sunday evening, starts 17:30 to 19:30, 30 minutes, two carers
                Slot { id: 429, availability: 33, ideal_start: 0, earliest_start: 1050, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
            ],
        },
        julliet: ServiceUser {
            id: 30,
            /// no limit
            distinct_staff_per_day: 0,
            /// no limit
            staff_call_per_day: 0,
            slots: &[
                /// Monday morning, starts 07:00 to 08:00, 45 minutes, two carers
                Slot { id: 186, availability: 0, ideal_start: 0, earliest_start: 420, latest_start: 480, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Monday lunch, starts 12:30 to 14:00, 30 minutes, two carers
                Slot { id: 187, availability: 1, ideal_start: 0, earliest_start: 750, latest_start: 840, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Monday tea, starts 15:00 to 16:00, 30 minutes, two carers
                Slot { id: 188, availability: 2, ideal_start: 0, earliest_start: 900, latest_start: 960, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Monday evening, starts 18:30 to 20:00, 30 minutes, two carers
                Slot { id: 189, availability: 3, ideal_start: 0, earliest_start: 1110, latest_start: 1200, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Monday night, starts 22:00, 9 hours, one carer
                Slot { id: 190, availability: 4, ideal_start: 0, earliest_start: 1320, latest_start: 1320, duration_mins: 540, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Tuesday morning, starts 07:00 to 08:00, 45 minutes, two carers
                Slot { id: 191, availability: 5, ideal_start: 0, earliest_start: 420, latest_start: 480, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Tuesday lunch, starts 13:29, 30 minutes, two carers
                Slot { id: 192, availability: 6, ideal_start: 0, earliest_start: 809, latest_start: 809, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Tuesday tea, starts 15:59, 30 minutes, two carers
                Slot { id: 193, availability: 7, ideal_start: 0, earliest_start: 959, latest_start: 959, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Tuesday evening, starts 18:59, 30 minutes, two carers
                Slot { id: 194, availability: 8, ideal_start: 0, earliest_start: 1139, latest_start: 1139, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Tuesday night, starts 22:00, 9 hours, one carer
                Slot { id: 195, availability: 9, ideal_start: 0, earliest_start: 1320, latest_start: 1320, duration_mins: 540, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Wednesday morning, starts 07:00 to 08:00, 45 minutes, two carers
                Slot { id: 196, availability: 10, ideal_start: 0, earliest_start: 420, latest_start: 480, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Wednesday lunch, starts 12:30 to 14:00, 30 minutes, two carers
                Slot { id: 197, availability: 11, ideal_start: 0, earliest_start: 750, latest_start: 840, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Wednesday tea, starts 15:00 to 16:00, 30 minutes, two carers
                Slot { id: 198, availability: 12, ideal_start: 0, earliest_start: 900, latest_start: 960, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Wednesday evening, starts 18:30 to 20:00, 30 minutes, two carers
                Slot { id: 199, availability: 13, ideal_start: 0, earliest_start: 1110, latest_start: 1200, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Wednesday night, starts 22:00, 9 hours, one carer
                Slot { id: 200, availability: 14, ideal_start: 0, earliest_start: 1320, latest_start: 1320, duration_mins: 540, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Thursday morning, starts 07:00 to 08:00, 45 minutes, two carers
                Slot { id: 201, availability: 15, ideal_start: 0, earliest_start: 420, latest_start: 480, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Thursday lunch, starts 12:30 to 14:00, 30 minutes, two carers
                Slot { id: 202, availability: 16, ideal_start: 0, earliest_start: 750, latest_start: 840, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Thursday tea, starts 15:00 to 16:00, 30 minutes, two carers
                Slot { id: 203, availability: 17, ideal_start: 0, earliest_start: 900, latest_start: 960, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Thursday evening, starts 18:30 to 20:00, 30 minutes, two carers
                Slot { id: 204, availability: 18, ideal_start: 0, earliest_start: 1110, latest_start: 1200, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Thursday night, starts 22:00, 9 hours, one carer
                Slot { id: 205, availability: 19, ideal_start: 0, earliest_start: 1320, latest_start: 1320, duration_mins: 540, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Friday morning, starts 07:00 to 08:00, 45 minutes, two carers
                Slot { id: 206, availability: 20, ideal_start: 0, earliest_start: 420, latest_start: 480, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Friday lunch, starts 12:30 to 14:00, 30 minutes, two carers
                Slot { id: 207, availability: 21, ideal_start: 0, earliest_start: 750, latest_start: 840, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Friday tea, starts 15:00 to 16:00, 30 minutes, two carers
                Slot { id: 208, availability: 22, ideal_start: 0, earliest_start: 900, latest_start: 960, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Friday evening, starts 18:30 to 20:00, 30 minutes, two carers
                Slot { id: 209, availability: 23, ideal_start: 0, earliest_start: 1110, latest_start: 1200, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Friday night, starts 22:00, 9 hours, one carer
                Slot { id: 210, availability: 24, ideal_start: 0, earliest_start: 1320, latest_start: 1320, duration_mins: 540, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Saturday morning, starts 07:00 to 08:00, 45 minutes, two carers
                Slot { id: 211, availability: 25, ideal_start: 0, earliest_start: 420, latest_start: 480, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Saturday lunch, starts 12:30 to 14:00, 30 minutes, two carers
                Slot { id: 212, availability: 26, ideal_start: 0, earliest_start: 750, latest_start: 840, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Saturday tea, starts 15:00 to 16:00, 30 minutes, two carers
                Slot { id: 213, availability: 27, ideal_start: 0, earliest_start: 900, latest_start: 960, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Saturday evening, starts 18:30 to 20:00, 30 minutes, two carers
                Slot { id: 214, availability: 28, ideal_start: 0, earliest_start: 1110, latest_start: 1200, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Saturday night, starts 22:00, 9 hours, one carer
                Slot { id: 215, availability: 29, ideal_start: 0, earliest_start: 1320, latest_start: 1320, duration_mins: 540, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Sunday morning, starts 07:00 to 08:00, 45 minutes, two carers
                Slot { id: 216, availability: 30, ideal_start: 0, earliest_start: 420, latest_start: 480, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Sunday lunch, starts 12:30 to 14:00, 30 minutes, two carers
                Slot { id: 217, availability: 31, ideal_start: 0, earliest_start: 750, latest_start: 840, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Sunday tea, starts 15:00 to 16:00, 30 minutes, two carers
                Slot { id: 218, availability: 32, ideal_start: 0, earliest_start: 900, latest_start: 960, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Sunday evening, starts 18:30 to 20:00, 30 minutes, two carers
                Slot { id: 219, availability: 33, ideal_start: 0, earliest_start: 1110, latest_start: 1200, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Sunday night, starts 22:00, 9 hours, one carer
                Slot { id: 220, availability: 34, ideal_start: 0, earliest_start: 1320, latest_start: 1320, duration_mins: 540, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
            ],
        },
        joy: ServiceUser {
            id: 31,
            /// no limit
            distinct_staff_per_day: 0,
            /// no limit
            staff_call_per_day: 0,
            slots: &[
                /// Monday morning, starts 10:00 to 11:30, 1 hour, one carer
                Slot { id: 291, availability: 0, ideal_start: 0, earliest_start: 600, latest_start: 690, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Monday evening, starts 16:00 to 17:30, 1 hour, one carer
                Slot { id: 294, availability: 3, ideal_start: 0, earliest_start: 960, latest_start: 1050, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Tuesday morning, starts 10:44, 1 hour, one carer
                Slot { id: 296, availability: 5, ideal_start: 0, earliest_start: 644, latest_start: 644, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Tuesday evening, starts 16:00 to 17:30, 1 hour, one carer
                Slot { id: 299, availability: 8, ideal_start: 0, earliest_start: 960, latest_start: 1050, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Wednesday morning, starts 10:00 to 11:30, 1 hour, one carer
                Slot { id: 301, availability: 10, ideal_start: 0, earliest_start: 600, latest_start: 690, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Wednesday evening, starts 16:00 to 17:30, 1 hour, one carer
                Slot { id: 304, availability: 13, ideal_start: 0, earliest_start: 960, latest_start: 1050, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Thursday morning, starts 10:00 to 11:30, 1 hour, one carer
                Slot { id: 306, availability: 15, ideal_start: 0, earliest_start: 600, latest_start: 690, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Thursday evening, starts 16:00 to 17:30, 1 hour, one carer
                Slot { id: 309, availability: 18, ideal_start: 0, earliest_start: 960, latest_start: 1050, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Friday morning, starts 10:00 to 11:30, 1 hour, one carer
                Slot { id: 311, availability: 20, ideal_start: 0, earliest_start: 600, latest_start: 690, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Friday evening, starts 16:00 to 17:30, 1 hour, one carer
                Slot { id: 314, availability: 23, ideal_start: 0, earliest_start: 960, latest_start: 1050, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Saturday morning, starts 10:00 to 11:30, 1 hour, one carer
                Slot { id: 316, availability: 25, ideal_start: 0, earliest_start: 600, latest_start: 690, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Saturday evening, starts 16:00 to 17:30, 1 hour, one carer
                Slot { id: 319, availability: 28, ideal_start: 0, earliest_start: 960, latest_start: 1050, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Sunday morning, starts 10:00 to 11:30, 1 hour, one carer
                Slot { id: 321, availability: 30, ideal_start: 0, earliest_start: 600, latest_start: 690, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Sunday lunch, starts 11:30, 2 hours, one carer
                Slot { id: 322, availability: 31, ideal_start: 0, earliest_start: 690, latest_start: 690, duration_mins: 120, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Sunday evening, starts 16:00 to 17:30, 1 hour, one carer
                Slot { id: 324, availability: 33, ideal_start: 0, earliest_start: 960, latest_start: 1050, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
            ],
        },
        kay: ServiceUser {
            id: 32,
            /// no limit
            distinct_staff_per_day: 0,
            /// no limit
            staff_call_per_day: 0,
            slots: &[
                /// Monday morning, starts 07:45 to 09:30, 45 minutes, two carers, ideal start 09:00
                Slot { id: 256, availability: 0, ideal_start: 540, earliest_start: 465, latest_start: 570, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Monday lunch, starts 13:00 to 14:30, 30 minutes, one carer
                Slot { id: 257, availability: 1, ideal_start: 0, earliest_start: 780, latest_start: 870, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Monday evening, starts 18:30 to 19:30, 30 minutes, one carer
                Slot { id: 259, availability: 3, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Tuesday morning, starts 08:09, 45 minutes, two carers
                Slot { id: 261, availability: 5, ideal_start: 0, earliest_start: 489, latest_start: 489, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Tuesday lunch, starts 14:08, 30 minutes, one carer
                Slot { id: 262, availability: 6, ideal_start: 0, earliest_start: 848, latest_start: 848, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Tuesday evening, starts 19:00, 30 minutes, one carer
                Slot { id: 264, availability: 8, ideal_start: 0, earliest_start: 1140, latest_start: 1140, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Wednesday morning, starts 07:45 to 09:30, 45 minutes, two carers, ideal start 09:00
                Slot { id: 266, availability: 10, ideal_start: 540, earliest_start: 465, latest_start: 570, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Wednesday lunch, starts 13:00 to 14:30, 30 minutes, one carer
                Slot { id: 267, availability: 11, ideal_start: 0, earliest_start: 780, latest_start: 870, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Wednesday evening, starts 18:30 to 19:30, 30 minutes, one carer
                Slot { id: 269, availability: 13, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Thursday morning, starts 07:45 to 09:30, 45 minutes, two carers, ideal start 09:00
                Slot { id: 271, availability: 15, ideal_start: 540, earliest_start: 465, latest_start: 570, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Thursday lunch, starts 13:00 to 14:30, 30 minutes, one carer
                Slot { id: 272, availability: 16, ideal_start: 0, earliest_start: 780, latest_start: 870, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Thursday evening, starts 18:30 to 19:30, 30 minutes, one carer
                Slot { id: 274, availability: 18, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Friday morning, starts 07:45 to 09:30, 45 minutes, two carers, ideal start 09:00
                Slot { id: 276, availability: 20, ideal_start: 540, earliest_start: 465, latest_start: 570, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Friday lunch, starts 13:00 to 14:30, 30 minutes, one carer
                Slot { id: 277, availability: 21, ideal_start: 0, earliest_start: 780, latest_start: 870, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Friday evening, starts 18:30 to 19:30, 30 minutes, one carer
                Slot { id: 279, availability: 23, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Saturday morning, starts 07:45 to 09:30, 45 minutes, two carers, ideal start 09:00
                Slot { id: 281, availability: 25, ideal_start: 540, earliest_start: 465, latest_start: 570, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Saturday lunch, starts 13:00 to 14:30, 30 minutes, one carer
                Slot { id: 282, availability: 26, ideal_start: 0, earliest_start: 780, latest_start: 870, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Saturday evening, starts 18:30 to 19:30, 30 minutes, one carer
                Slot { id: 284, availability: 28, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Sunday morning, starts 07:45 to 09:30, 45 minutes, two carers, ideal start 09:00
                Slot { id: 286, availability: 30, ideal_start: 540, earliest_start: 465, latest_start: 570, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Sunday lunch, starts 13:00 to 14:30, 30 minutes, one carer
                Slot { id: 287, availability: 31, ideal_start: 0, earliest_start: 780, latest_start: 870, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Sunday evening, starts 18:30 to 19:30, 30 minutes, one carer
                Slot { id: 289, availability: 33, ideal_start: 0, earliest_start: 1110, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
            ],
        },
        mana: ServiceUser {
            id: 35,
            /// no limit
            distinct_staff_per_day: 0,
            /// no limit
            staff_call_per_day: 0,
            slots: &[
                // /// Monday morning, starts 08:00 to 09:30, 1 hour, one carer, with permission until 09:45
                // Slot { id: 816, availability: 0, ideal_start: 0, earliest_start: 480, latest_start: 570, duration_mins: 60, permissioned_from: 0, permissioned_to: 585, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                // /// Monday lunch, starts 12:30 to 14:00, 30 minutes, one carer
                // Slot { id: 817, availability: 1, ideal_start: 0, earliest_start: 750, latest_start: 840, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                // /// Monday tea, starts 15:30 to 16:30, 30 minutes, one carer
                // Slot { id: 818, availability: 2, ideal_start: 0, earliest_start: 930, latest_start: 990, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                // /// Monday evening, starts 19:00 to 20:00, 30 minutes, one carer
                // Slot { id: 819, availability: 3, ideal_start: 0, earliest_start: 1140, latest_start: 1200, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Tuesday morning, starts 08:00, 1 hour, one carer
                Slot { id: 821, availability: 5, ideal_start: 0, earliest_start: 480, latest_start: 480, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Tuesday lunch, starts 13:30, 30 minutes, one carer
                Slot { id: 822, availability: 6, ideal_start: 0, earliest_start: 810, latest_start: 810, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Tuesday tea, starts 16:30, 30 minutes, one carer
                Slot { id: 823, availability: 7, ideal_start: 0, earliest_start: 990, latest_start: 990, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Tuesday evening, starts 19:30, 30 minutes, one carer
                Slot { id: 824, availability: 8, ideal_start: 0, earliest_start: 1170, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Wednesday morning, starts 08:00 to 09:30, 1 hour, one carer, with permission until 09:45
                Slot { id: 826, availability: 10, ideal_start: 0, earliest_start: 480, latest_start: 570, duration_mins: 60, permissioned_from: 0, permissioned_to: 585, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Wednesday lunch, starts 12:30 to 14:00, 30 minutes, one carer
                Slot { id: 827, availability: 11, ideal_start: 0, earliest_start: 750, latest_start: 840, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Wednesday tea, starts 15:30 to 16:30, 30 minutes, one carer
                Slot { id: 828, availability: 12, ideal_start: 0, earliest_start: 930, latest_start: 990, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Wednesday evening, starts 19:00 to 20:00, 30 minutes, one carer
                Slot { id: 829, availability: 13, ideal_start: 0, earliest_start: 1140, latest_start: 1200, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Thursday morning, starts 08:00 to 09:30, 1 hour, one carer, with permission until 09:45
                Slot { id: 831, availability: 15, ideal_start: 0, earliest_start: 480, latest_start: 570, duration_mins: 60, permissioned_from: 0, permissioned_to: 585, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Thursday lunch, starts 12:30 to 14:00, 30 minutes, one carer
                Slot { id: 832, availability: 16, ideal_start: 0, earliest_start: 750, latest_start: 840, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Thursday tea, starts 15:30 to 16:30, 30 minutes, one carer
                Slot { id: 833, availability: 17, ideal_start: 0, earliest_start: 930, latest_start: 990, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Thursday evening, starts 19:00 to 20:00, 30 minutes, one carer
                Slot { id: 834, availability: 18, ideal_start: 0, earliest_start: 1140, latest_start: 1200, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Friday morning, starts 08:00 to 09:30, 1 hour, one carer, with permission until 09:45
                Slot { id: 836, availability: 20, ideal_start: 0, earliest_start: 480, latest_start: 570, duration_mins: 60, permissioned_from: 0, permissioned_to: 585, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Friday lunch, starts 12:30 to 14:00, 30 minutes, one carer
                Slot { id: 837, availability: 21, ideal_start: 0, earliest_start: 750, latest_start: 840, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Friday tea, starts 15:30 to 16:30, 30 minutes, one carer
                Slot { id: 838, availability: 22, ideal_start: 0, earliest_start: 930, latest_start: 990, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Friday evening, starts 19:00 to 20:00, 30 minutes, one carer
                Slot { id: 839, availability: 23, ideal_start: 0, earliest_start: 1140, latest_start: 1200, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Saturday morning, starts 08:00 to 09:30, 1 hour, one carer, with permission until 09:45
                Slot { id: 841, availability: 25, ideal_start: 0, earliest_start: 480, latest_start: 570, duration_mins: 60, permissioned_from: 0, permissioned_to: 585, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Saturday lunch, starts 12:30 to 14:00, 30 minutes, one carer
                Slot { id: 842, availability: 26, ideal_start: 0, earliest_start: 750, latest_start: 840, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Saturday tea, starts 15:30 to 16:30, 30 minutes, one carer
                Slot { id: 843, availability: 27, ideal_start: 0, earliest_start: 930, latest_start: 990, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Saturday evening, starts 19:00 to 20:00, 30 minutes, one carer
                Slot { id: 844, availability: 28, ideal_start: 0, earliest_start: 1140, latest_start: 1200, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Sunday morning, starts 08:00 to 09:30, 1 hour, one carer, with permission until 09:45
                Slot { id: 846, availability: 30, ideal_start: 0, earliest_start: 480, latest_start: 570, duration_mins: 60, permissioned_from: 0, permissioned_to: 585, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Sunday lunch, starts 12:30 to 14:00, 30 minutes, one carer
                Slot { id: 847, availability: 31, ideal_start: 0, earliest_start: 750, latest_start: 840, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Sunday tea, starts 15:30 to 16:30, 30 minutes, one carer
                Slot { id: 848, availability: 32, ideal_start: 0, earliest_start: 930, latest_start: 990, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Sunday evening, starts 19:00 to 20:00, 30 minutes, one carer
                Slot { id: 849, availability: 33, ideal_start: 0, earliest_start: 1140, latest_start: 1200, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
            ],
        },
        ray: ServiceUser {
            id: 37,
            /// no limit
            distinct_staff_per_day: 0,
            /// no limit
            staff_call_per_day: 0,
            slots: &[
                /// Monday morning, starts 08:00, 2 hours, two carers
                Slot { id: 606, availability: 0, ideal_start: 0, earliest_start: 480, latest_start: 480, duration_mins: 120, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 15, max_early_leave_min: 15, staffs_early_leave_count: 1, staffs_required: 2, gender: 0 },
                /// Monday lunch, starts 11:45 to 12:00, 1 hour, two carers
                Slot { id: 607, availability: 1, ideal_start: 0, earliest_start: 705, latest_start: 720, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Monday evening, starts 17:15 to 17:30, 1 hour, two carers
                Slot { id: 609, availability: 3, ideal_start: 0, earliest_start: 1035, latest_start: 1050, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Tuesday morning, starts 08:00, 2 hours, two carers
                Slot { id: 611, availability: 5, ideal_start: 0, earliest_start: 480, latest_start: 480, duration_mins: 120, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 15, max_early_leave_min: 15, staffs_early_leave_count: 1, staffs_required: 2, gender: 0 },
                /// Tuesday lunch, starts 11:45 to 12:00, 1 hour, two carers
                Slot { id: 612, availability: 6, ideal_start: 0, earliest_start: 705, latest_start: 720, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Tuesday evening, starts 17:15 to 17:30, 1 hour, two carers
                Slot { id: 614, availability: 8, ideal_start: 0, earliest_start: 1035, latest_start: 1050, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Wednesday morning, starts 08:00, 2 hours, two carers
                Slot { id: 616, availability: 10, ideal_start: 0, earliest_start: 480, latest_start: 480, duration_mins: 120, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 15, max_early_leave_min: 15, staffs_early_leave_count: 1, staffs_required: 2, gender: 0 },
                /// Wednesday lunch, starts 11:45 to 12:00, 1 hour, two carers
                Slot { id: 617, availability: 11, ideal_start: 0, earliest_start: 705, latest_start: 720, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Wednesday evening, starts 17:15 to 17:30, 1 hour, two carers
                Slot { id: 619, availability: 13, ideal_start: 0, earliest_start: 1035, latest_start: 1050, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Thursday morning, starts 08:00, 2 hours, two carers
                Slot { id: 621, availability: 15, ideal_start: 0, earliest_start: 480, latest_start: 480, duration_mins: 120, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 15, max_early_leave_min: 15, staffs_early_leave_count: 1, staffs_required: 2, gender: 0 },
                /// Thursday lunch, starts 11:45 to 12:00, 1 hour, two carers
                Slot { id: 622, availability: 16, ideal_start: 0, earliest_start: 705, latest_start: 720, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Thursday evening, starts 17:15 to 17:30, 1 hour, two carers
                Slot { id: 624, availability: 18, ideal_start: 0, earliest_start: 1035, latest_start: 1050, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Friday morning, starts 08:00, 2 hours, two carers
                Slot { id: 626, availability: 20, ideal_start: 0, earliest_start: 480, latest_start: 480, duration_mins: 120, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 15, max_early_leave_min: 15, staffs_early_leave_count: 1, staffs_required: 2, gender: 0 },
                /// Friday lunch, starts 11:45 to 12:00, 1 hour, two carers
                Slot { id: 627, availability: 21, ideal_start: 0, earliest_start: 705, latest_start: 720, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Friday evening, starts 17:15 to 17:30, 1 hour, two carers
                Slot { id: 629, availability: 23, ideal_start: 0, earliest_start: 1035, latest_start: 1050, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Saturday morning, starts 08:00, 2 hours, two carers
                Slot { id: 631, availability: 25, ideal_start: 0, earliest_start: 480, latest_start: 480, duration_mins: 120, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 15, max_early_leave_min: 15, staffs_early_leave_count: 1, staffs_required: 2, gender: 0 },
                /// Saturday lunch, starts 11:45 to 12:00, 1 hour, two carers
                Slot { id: 632, availability: 26, ideal_start: 0, earliest_start: 705, latest_start: 720, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Saturday evening, starts 17:15 to 17:30, 1 hour, two carers
                Slot { id: 634, availability: 28, ideal_start: 0, earliest_start: 1035, latest_start: 1050, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Sunday morning, starts 08:00, 2 hours, two carers
                Slot { id: 636, availability: 30, ideal_start: 0, earliest_start: 480, latest_start: 480, duration_mins: 120, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 15, max_early_leave_min: 15, staffs_early_leave_count: 1, staffs_required: 2, gender: 0 },
                /// Sunday lunch, starts 11:45 to 12:00, 1 hour, two carers
                Slot { id: 637, availability: 31, ideal_start: 0, earliest_start: 705, latest_start: 720, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Sunday evening, starts 17:15 to 17:30, 1 hour, two carers
                Slot { id: 639, availability: 33, ideal_start: 0, earliest_start: 1035, latest_start: 1050, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 5, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
            ],
        },
        rhia: ServiceUser {
            id: 38,
            /// no limit
            distinct_staff_per_day: 0,
            /// no limit
            staff_call_per_day: 0,
            slots: &[
                /// Monday morning, starts 07:45 to 08:00, 45 minutes, one carer
                Slot { id: 501, availability: 0, ideal_start: 0, earliest_start: 465, latest_start: 480, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 30, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Monday lunch, starts 13:00 to 14:30, 30 minutes, one carer
                Slot { id: 502, availability: 1, ideal_start: 0, earliest_start: 780, latest_start: 870, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Monday evening, starts 18:30 to 20:00, 30 minutes, one carer
                Slot { id: 504, availability: 3, ideal_start: 0, earliest_start: 1110, latest_start: 1200, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Tuesday morning, starts 07:53, 45 minutes, one carer
                Slot { id: 506, availability: 5, ideal_start: 0, earliest_start: 473, latest_start: 473, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 30, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Tuesday lunch, starts 14:02, 30 minutes, one carer
                Slot { id: 507, availability: 6, ideal_start: 0, earliest_start: 842, latest_start: 842, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Tuesday evening, starts 18:36, 30 minutes, one carer
                Slot { id: 509, availability: 8, ideal_start: 0, earliest_start: 1116, latest_start: 1116, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Wednesday morning, starts 07:45 to 08:00, 45 minutes, one carer
                Slot { id: 511, availability: 10, ideal_start: 0, earliest_start: 465, latest_start: 480, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 30, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Wednesday lunch, starts 13:00 to 14:30, 30 minutes, one carer
                Slot { id: 512, availability: 11, ideal_start: 0, earliest_start: 780, latest_start: 870, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Wednesday evening, starts 18:30 to 20:00, 30 minutes, one carer
                Slot { id: 514, availability: 13, ideal_start: 0, earliest_start: 1110, latest_start: 1200, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Thursday morning, starts 07:45 to 08:00, 45 minutes, one carer
                Slot { id: 516, availability: 15, ideal_start: 0, earliest_start: 465, latest_start: 480, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 30, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Thursday lunch, starts 13:00 to 14:30, 30 minutes, one carer
                Slot { id: 517, availability: 16, ideal_start: 0, earliest_start: 780, latest_start: 870, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Thursday evening, starts 18:30 to 20:00, 30 minutes, one carer
                Slot { id: 519, availability: 18, ideal_start: 0, earliest_start: 1110, latest_start: 1200, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Friday morning, starts 07:45 to 08:00, 45 minutes, one carer
                Slot { id: 521, availability: 20, ideal_start: 0, earliest_start: 465, latest_start: 480, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 30, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Friday lunch, starts 13:00 to 14:30, 30 minutes, one carer
                Slot { id: 522, availability: 21, ideal_start: 0, earliest_start: 780, latest_start: 870, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Friday evening, starts 18:30 to 20:00, 30 minutes, one carer
                Slot { id: 524, availability: 23, ideal_start: 0, earliest_start: 1110, latest_start: 1200, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Saturday morning, starts 07:45 to 08:00, 45 minutes, one carer
                Slot { id: 526, availability: 25, ideal_start: 0, earliest_start: 465, latest_start: 480, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 30, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Saturday lunch, starts 13:00 to 14:30, 30 minutes, one carer
                Slot { id: 527, availability: 26, ideal_start: 0, earliest_start: 780, latest_start: 870, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Saturday evening, starts 18:30 to 20:00, 30 minutes, one carer
                Slot { id: 529, availability: 28, ideal_start: 0, earliest_start: 1110, latest_start: 1200, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Sunday morning, starts 07:45 to 08:00, 45 minutes, one carer
                Slot { id: 531, availability: 30, ideal_start: 0, earliest_start: 465, latest_start: 480, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 30, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Sunday lunch, starts 13:00 to 14:30, 30 minutes, one carer
                Slot { id: 532, availability: 31, ideal_start: 0, earliest_start: 780, latest_start: 870, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Sunday evening, starts 18:30 to 20:00, 30 minutes, one carer
                Slot { id: 534, availability: 33, ideal_start: 0, earliest_start: 1110, latest_start: 1200, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
            ],
        },
        sara: ServiceUser {
            id: 39,
            /// no limit
            distinct_staff_per_day: 0,
            /// no limit
            staff_call_per_day: 0,
            slots: &[
                /// Monday lunch, starts 12:30, 1 hour, one carer
                Slot { id: 642, availability: 1, ideal_start: 0, earliest_start: 750, latest_start: 750, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Monday evening, starts 19:00 to 19:30, 30 minutes, one carer
                Slot { id: 644, availability: 3, ideal_start: 0, earliest_start: 1140, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Tuesday lunch, starts 12:30, 1 hour, one carer
                Slot { id: 647, availability: 6, ideal_start: 0, earliest_start: 750, latest_start: 750, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Tuesday evening, starts 19:00 to 19:30, 30 minutes, one carer
                Slot { id: 649, availability: 8, ideal_start: 0, earliest_start: 1140, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Wednesday lunch, starts 12:30, 1 hour, one carer
                Slot { id: 652, availability: 11, ideal_start: 0, earliest_start: 750, latest_start: 750, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Wednesday evening, starts 19:00 to 19:30, 30 minutes, one carer
                Slot { id: 654, availability: 13, ideal_start: 0, earliest_start: 1140, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Thursday lunch, starts 12:15 to 12:45, 1 hour, one carer, with permission until 13:00
                Slot { id: 657, availability: 16, ideal_start: 0, earliest_start: 735, latest_start: 765, duration_mins: 60, permissioned_from: 0, permissioned_to: 780, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Thursday evening, starts 19:00 to 19:30, 30 minutes, one carer
                Slot { id: 659, availability: 18, ideal_start: 0, earliest_start: 1140, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Friday lunch, starts 12:15 to 12:45, 1 hour, one carer, with permission until 13:00
                Slot { id: 662, availability: 21, ideal_start: 0, earliest_start: 735, latest_start: 765, duration_mins: 60, permissioned_from: 0, permissioned_to: 780, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Friday evening, starts 19:00 to 19:30, 30 minutes, one carer
                Slot { id: 664, availability: 23, ideal_start: 0, earliest_start: 1140, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Saturday lunch, starts 12:15 to 12:45, 1 hour, one carer, with permission until 13:00
                Slot { id: 667, availability: 26, ideal_start: 0, earliest_start: 735, latest_start: 765, duration_mins: 60, permissioned_from: 0, permissioned_to: 780, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Saturday evening, starts 19:00 to 19:30, 30 minutes, one carer
                Slot { id: 669, availability: 28, ideal_start: 0, earliest_start: 1140, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Sunday lunch, starts 12:15 to 12:45, 1 hour, one carer, with permission until 13:00
                Slot { id: 672, availability: 31, ideal_start: 0, earliest_start: 735, latest_start: 765, duration_mins: 60, permissioned_from: 0, permissioned_to: 780, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Sunday evening, starts 19:00 to 19:30, 30 minutes, one carer
                Slot { id: 674, availability: 33, ideal_start: 0, earliest_start: 1140, latest_start: 1170, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
            ],
        },
        wade: ServiceUser {
            id: 40,
            /// no limit
            distinct_staff_per_day: 0,
            /// no limit
            staff_call_per_day: 0,
            slots: &[
                /// Monday morning, starts 09:00 to 10:30, 1 hour, two carers
                Slot { id: 536, availability: 0, ideal_start: 0, earliest_start: 540, latest_start: 630, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Monday lunch, starts 13:00 to 14:30, 30 minutes, two carers
                Slot { id: 537, availability: 1, ideal_start: 0, earliest_start: 780, latest_start: 870, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Monday evening, starts 17:30 to 18:30, 30 minutes, two carers
                Slot { id: 539, availability: 3, ideal_start: 0, earliest_start: 1050, latest_start: 1110, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Tuesday morning, starts 10:30, 1 hour, two carers
                Slot { id: 541, availability: 5, ideal_start: 0, earliest_start: 630, latest_start: 630, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Tuesday lunch, starts 14:30, 30 minutes, two carers
                Slot { id: 542, availability: 6, ideal_start: 0, earliest_start: 870, latest_start: 870, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Tuesday evening, starts 17:30 to 18:30, 30 minutes, two carers
                Slot { id: 544, availability: 8, ideal_start: 0, earliest_start: 1050, latest_start: 1110, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Wednesday morning, starts 09:00 to 10:30, 1 hour, two carers
                Slot { id: 546, availability: 10, ideal_start: 0, earliest_start: 540, latest_start: 630, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Wednesday lunch, starts 13:00 to 14:30, 30 minutes, two carers
                Slot { id: 547, availability: 11, ideal_start: 0, earliest_start: 780, latest_start: 870, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Wednesday evening, starts 17:30 to 18:30, 30 minutes, two carers
                Slot { id: 549, availability: 13, ideal_start: 0, earliest_start: 1050, latest_start: 1110, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Thursday morning, starts 09:00 to 10:30, 1 hour, two carers
                Slot { id: 551, availability: 15, ideal_start: 0, earliest_start: 540, latest_start: 630, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Thursday lunch, starts 13:00 to 14:30, 30 minutes, two carers
                Slot { id: 552, availability: 16, ideal_start: 0, earliest_start: 780, latest_start: 870, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Thursday evening, starts 17:30 to 18:30, 30 minutes, two carers
                Slot { id: 554, availability: 18, ideal_start: 0, earliest_start: 1050, latest_start: 1110, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Friday morning, starts 09:00 to 10:30, 1 hour, two carers
                Slot { id: 556, availability: 20, ideal_start: 0, earliest_start: 540, latest_start: 630, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Friday lunch, starts 13:00 to 14:30, 30 minutes, two carers
                Slot { id: 557, availability: 21, ideal_start: 0, earliest_start: 780, latest_start: 870, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Friday evening, starts 17:30 to 18:30, 30 minutes, two carers
                Slot { id: 559, availability: 23, ideal_start: 0, earliest_start: 1050, latest_start: 1110, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Saturday morning, starts 09:00 to 10:30, 1 hour, two carers
                Slot { id: 561, availability: 25, ideal_start: 0, earliest_start: 540, latest_start: 630, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Saturday lunch, starts 13:00 to 14:30, 30 minutes, two carers
                Slot { id: 562, availability: 26, ideal_start: 0, earliest_start: 780, latest_start: 870, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Saturday evening, starts 17:30 to 18:30, 30 minutes, two carers
                Slot { id: 564, availability: 28, ideal_start: 0, earliest_start: 1050, latest_start: 1110, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Sunday morning, starts 09:00 to 10:30, 1 hour, two carers
                Slot { id: 566, availability: 30, ideal_start: 0, earliest_start: 540, latest_start: 630, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Sunday lunch, starts 13:00 to 14:30, 30 minutes, two carers
                Slot { id: 567, availability: 31, ideal_start: 0, earliest_start: 780, latest_start: 870, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
                /// Sunday evening, starts 17:30 to 18:30, 30 minutes, two carers
                Slot { id: 569, availability: 33, ideal_start: 0, earliest_start: 1050, latest_start: 1110, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 2, gender: 0 },
            ],
        },
        evel: ServiceUser {
            id: 41,
            /// no limit
            distinct_staff_per_day: 0,
            /// no limit
            staff_call_per_day: 0,
            slots: &[
                /// Monday morning, starts 11:00 to 12:30, 30 minutes, one carer
                Slot { id: 746, availability: 0, ideal_start: 0, earliest_start: 660, latest_start: 750, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Wednesday morning, starts 11:00 to 12:30, 30 minutes, one carer
                Slot { id: 756, availability: 10, ideal_start: 0, earliest_start: 660, latest_start: 750, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Friday morning, starts 11:00 to 12:30, 30 minutes, one carer
                Slot { id: 766, availability: 20, ideal_start: 0, earliest_start: 660, latest_start: 750, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
            ],
        },
        kevi: ServiceUser {
            id: 5640,
            /// no limit
            distinct_staff_per_day: 0,
            /// no limit
            staff_call_per_day: 0,
            slots: &[],
        },
        rama: ServiceUser {
            id: 31413,
            /// no limit
            distinct_staff_per_day: 0,
            /// no limit
            staff_call_per_day: 0,
            slots: &[
                /// Monday morning, starts 08:45 to 09:15, 1 hour, one carer, ideal start 09:00
                Slot { id: 31417, availability: 0, ideal_start: 540, earliest_start: 525, latest_start: 555, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Monday tea, starts 16:45 to 17:15, 45 minutes, one carer, ideal start 17:00
                Slot { id: 31421, availability: 2, ideal_start: 1020, earliest_start: 1005, latest_start: 1035, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Tuesday morning, starts 08:45 to 09:15, 1 hour, one carer, ideal start 09:00
                Slot { id: 31427, availability: 5, ideal_start: 540, earliest_start: 525, latest_start: 555, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Tuesday tea, starts 16:45 to 17:15, 45 minutes, one carer, ideal start 17:00
                Slot { id: 31431, availability: 7, ideal_start: 1020, earliest_start: 1005, latest_start: 1035, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Wednesday morning, starts 08:45 to 09:15, 1 hour, one carer, ideal start 09:00
                Slot { id: 31437, availability: 10, ideal_start: 540, earliest_start: 525, latest_start: 555, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Wednesday tea, starts 16:45 to 17:15, 45 minutes, one carer, ideal start 17:00
                Slot { id: 31441, availability: 12, ideal_start: 1020, earliest_start: 1005, latest_start: 1035, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Thursday morning, starts 08:45 to 09:15, 1 hour, one carer, ideal start 09:00
                Slot { id: 31447, availability: 15, ideal_start: 540, earliest_start: 525, latest_start: 555, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Thursday tea, starts 16:45 to 17:15, 45 minutes, one carer, ideal start 17:00
                Slot { id: 31451, availability: 17, ideal_start: 1020, earliest_start: 1005, latest_start: 1035, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Friday morning, starts 08:45 to 09:15, 1 hour, one carer, ideal start 09:00
                Slot { id: 31457, availability: 20, ideal_start: 540, earliest_start: 525, latest_start: 555, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Friday tea, starts 16:45 to 17:15, 45 minutes, one carer, ideal start 17:00
                Slot { id: 31461, availability: 22, ideal_start: 1020, earliest_start: 1005, latest_start: 1035, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Saturday morning, starts 08:45 to 09:15, 1 hour, one carer, ideal start 09:00
                Slot { id: 31467, availability: 25, ideal_start: 540, earliest_start: 525, latest_start: 555, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Saturday tea, starts 16:45 to 17:15, 45 minutes, one carer, ideal start 17:00
                Slot { id: 31471, availability: 27, ideal_start: 1020, earliest_start: 1005, latest_start: 1035, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Sunday morning, starts 08:45 to 09:15, 1 hour, one carer, ideal start 09:00
                Slot { id: 31477, availability: 30, ideal_start: 540, earliest_start: 525, latest_start: 555, duration_mins: 60, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Sunday tea, starts 16:45 to 17:15, 45 minutes, one carer, ideal start 17:00
                Slot { id: 31481, availability: 32, ideal_start: 1020, earliest_start: 1005, latest_start: 1035, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 0, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
            ],
        },
        molly: ServiceUser {
            id: 36,
            /// no limit
            distinct_staff_per_day: 0,
            /// no limit
            staff_call_per_day: 0,
            slots: &[
                // /// Monday morning, starts 08:45 to 09:15, 45 minutes, one carer
                // Slot { id: 81, availability: 0, ideal_start: 0, earliest_start: 525, latest_start: 555, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                // /// Monday lunch, starts 12:30, 30 minutes, one carer
                // Slot { id: 82, availability: 1, ideal_start: 0, earliest_start: 750, latest_start: 750, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                // /// Monday tea, starts 16:00, 30 minutes, one carer
                // Slot { id: 83, availability: 2, ideal_start: 0, earliest_start: 960, latest_start: 960, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                // /// Monday evening, starts 19:00, 30 minutes, one carer
                // Slot { id: 84, availability: 3, ideal_start: 0, earliest_start: 1140, latest_start: 1140, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                // /// Tuesday morning, starts 08:45 to 09:15, 45 minutes, one carer
                // Slot { id: 86, availability: 5, ideal_start: 0, earliest_start: 525, latest_start: 555, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                // /// Tuesday lunch, starts 12:30, 30 minutes, one carer
                // Slot { id: 87, availability: 6, ideal_start: 0, earliest_start: 750, latest_start: 750, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                // /// Tuesday tea, starts 16:00, 30 minutes, one carer
                // Slot { id: 88, availability: 7, ideal_start: 0, earliest_start: 960, latest_start: 960, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                // /// Tuesday evening, starts 19:00, 30 minutes, one carer
                // Slot { id: 89, availability: 8, ideal_start: 0, earliest_start: 1140, latest_start: 1140, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                // /// Wednesday morning, starts 08:45 to 09:15, 45 minutes, one carer
                // Slot { id: 91, availability: 10, ideal_start: 0, earliest_start: 525, latest_start: 555, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                // /// Wednesday lunch, starts 12:30, 30 minutes, one carer
                // Slot { id: 92, availability: 11, ideal_start: 0, earliest_start: 750, latest_start: 750, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                // /// Wednesday tea, starts 16:00, 30 minutes, one carer
                // Slot { id: 93, availability: 12, ideal_start: 0, earliest_start: 960, latest_start: 960, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                // /// Wednesday evening, starts 19:00, 30 minutes, one carer
                // Slot { id: 94, availability: 13, ideal_start: 0, earliest_start: 1140, latest_start: 1140, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                // /// Thursday morning, starts 08:45 to 09:15, 45 minutes, one carer
                // Slot { id: 96, availability: 15, ideal_start: 0, earliest_start: 525, latest_start: 555, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                // /// Thursday lunch, starts 12:30, 30 minutes, one carer
                // Slot { id: 97, availability: 16, ideal_start: 0, earliest_start: 750, latest_start: 750, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                // /// Thursday tea, starts 16:00, 30 minutes, one carer
                // Slot { id: 98, availability: 17, ideal_start: 0, earliest_start: 960, latest_start: 960, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                // /// Thursday evening, starts 19:00, 30 minutes, one carer
                // Slot { id: 99, availability: 18, ideal_start: 0, earliest_start: 1140, latest_start: 1140, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                // /// Friday morning, starts 08:45 to 09:15, 45 minutes, one carer
                // Slot { id: 101, availability: 20, ideal_start: 0, earliest_start: 525, latest_start: 555, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                // /// Friday lunch, starts 12:30, 30 minutes, one carer
                // Slot { id: 102, availability: 21, ideal_start: 0, earliest_start: 750, latest_start: 750, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                // /// Friday tea, starts 16:00, 30 minutes, one carer
                // Slot { id: 103, availability: 22, ideal_start: 0, earliest_start: 960, latest_start: 960, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                // /// Friday evening, starts 19:00, 30 minutes, one carer
                // Slot { id: 104, availability: 23, ideal_start: 0, earliest_start: 1140, latest_start: 1140, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                // /// Saturday morning, starts 08:45 to 09:15, 45 minutes, one carer
                // Slot { id: 106, availability: 25, ideal_start: 0, earliest_start: 525, latest_start: 555, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                // /// Saturday lunch, starts 12:30, 30 minutes, one carer
                // Slot { id: 107, availability: 26, ideal_start: 0, earliest_start: 750, latest_start: 750, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                // /// Saturday tea, starts 16:00, 30 minutes, one carer
                // Slot { id: 108, availability: 27, ideal_start: 0, earliest_start: 960, latest_start: 960, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                // /// Saturday evening, starts 19:00, 30 minutes, one carer
                // Slot { id: 109, availability: 28, ideal_start: 0, earliest_start: 1140, latest_start: 1140, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                // /// Sunday morning, starts 08:45 to 09:15, 45 minutes, one carer
                // Slot { id: 111, availability: 30, ideal_start: 0, earliest_start: 525, latest_start: 555, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                // /// Sunday lunch, starts 12:30, 30 minutes, one carer
                // Slot { id: 112, availability: 31, ideal_start: 0, earliest_start: 750, latest_start: 750, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                // /// Sunday tea, starts 16:00, 30 minutes, one carer
                // Slot { id: 113, availability: 32, ideal_start: 0, earliest_start: 960, latest_start: 960, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                // /// Sunday evening, starts 19:00, 30 minutes, one carer
                // Slot { id: 114, availability: 33, ideal_start: 0, earliest_start: 1140, latest_start: 1140, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
            ],
        },
        mays: ServiceUser {
            /// her Roundsys resident number: she is not in the care data
            id: 40033654,
            /// no limit
            distinct_staff_per_day: 0,
            /// no limit
            staff_call_per_day: 0,
            slots: &[
                /// Monday morning, starts 09:30 to 10:00, 45 minutes, one carer
                Slot { id: 4003365400, availability: 0, ideal_start: 0, earliest_start: 570, latest_start: 600, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Monday evening, starts 18:00 to 19:00, 30 minutes, one carer
                Slot { id: 4003365403, availability: 3, ideal_start: 0, earliest_start: 1080, latest_start: 1140, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Tuesday morning, starts 09:30 to 10:00, 45 minutes, one carer
                Slot { id: 4003365405, availability: 5, ideal_start: 0, earliest_start: 570, latest_start: 600, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Tuesday evening, starts 18:00 to 19:00, 30 minutes, one carer
                Slot { id: 4003365408, availability: 8, ideal_start: 0, earliest_start: 1080, latest_start: 1140, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Wednesday morning, starts 09:30 to 10:00, 45 minutes, one carer
                Slot { id: 4003365410, availability: 10, ideal_start: 0, earliest_start: 570, latest_start: 600, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Wednesday evening, starts 18:00 to 19:00, 30 minutes, one carer
                Slot { id: 4003365413, availability: 13, ideal_start: 0, earliest_start: 1080, latest_start: 1140, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Thursday morning, starts 09:30 to 10:00, 45 minutes, one carer
                Slot { id: 4003365415, availability: 15, ideal_start: 0, earliest_start: 570, latest_start: 600, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Thursday evening, starts 18:00 to 19:00, 30 minutes, one carer
                Slot { id: 4003365418, availability: 18, ideal_start: 0, earliest_start: 1080, latest_start: 1140, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Friday morning, starts 09:30 to 10:00, 45 minutes, one carer
                Slot { id: 4003365420, availability: 20, ideal_start: 0, earliest_start: 570, latest_start: 600, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Friday evening, starts 18:00 to 19:00, 30 minutes, one carer
                Slot { id: 4003365423, availability: 23, ideal_start: 0, earliest_start: 1080, latest_start: 1140, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Saturday morning, starts 09:30 to 10:00, 45 minutes, one carer
                Slot { id: 4003365425, availability: 25, ideal_start: 0, earliest_start: 570, latest_start: 600, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Saturday evening, starts 18:00 to 19:00, 30 minutes, one carer
                Slot { id: 4003365428, availability: 28, ideal_start: 0, earliest_start: 1080, latest_start: 1140, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Sunday morning, starts 09:30 to 10:00, 45 minutes, one carer
                Slot { id: 4003365430, availability: 30, ideal_start: 0, earliest_start: 570, latest_start: 600, duration_mins: 45, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
                /// Sunday evening, starts 18:00 to 19:00, 30 minutes, one carer
                Slot { id: 4003365433, availability: 33, ideal_start: 0, earliest_start: 1080, latest_start: 1140, duration_mins: 30, permissioned_from: 0, permissioned_to: 0, weight: 1, max_late_mins: 15, max_early_leave_min: 0, staffs_early_leave_count: 0, staffs_required: 1, gender: 0 },
            ],
        },
    };

    #[derive(Debug)]
    pub struct Whitelists {
        pub ambi: &'static [u64],
        pub ari: &'static [u64],
        pub bat: &'static [u64],
        pub chid: &'static [u64],
        pub dewa: &'static [u64],
        pub dian: &'static [u64],
        pub lyn: &'static [u64],
        pub emma: &'static [u64],
        pub freya: &'static [u64],
        pub flor: &'static [u64],
        pub gab: &'static [u64],
        pub tina: &'static [u64],
        pub lins: &'static [u64],
        pub lisa: &'static [u64],
        pub sura: &'static [u64],
        pub vict: &'static [u64],
        pub manj: &'static [u64],
    }

    /// Who each carer is permitted with, as ids. A service user's id: every visit of that service user. A slot's id: that one visit. Another carer's id: the two may do a two-carer visit together.
    pub const WHITELISTS: Whitelists = Whitelists {
        ambi: &[
            SERVICE_USERS.chan.id,
            SERVICE_USERS.gal.id,
            SERVICE_USERS.jed.id,
            SERVICE_USERS.jota.id,
            SERVICE_USERS.jen.id,
            SERVICE_USERS.julliet.id,
            SERVICE_USERS.joy.id,
            SERVICE_USERS.kay.id,
            SERVICE_USERS.mana.id,
            SERVICE_USERS.molly.id,
            SERVICE_USERS.mays.id,
            SERVICE_USERS.ray.id,
            SERVICE_USERS.rhia.id,
            SERVICE_USERS.sara.id,
            SERVICE_USERS.wade.id,
            SERVICE_USERS.evel.id,
            SERVICE_USERS.kevi.id,
            SERVICE_USERS.rama.id,
            STAFFS.ari.id,
            STAFFS.bat.id,
            STAFFS.chid.id,
            STAFFS.dewa.id,
            STAFFS.dian.id,
            STAFFS.lyn.id,
            STAFFS.emma.id,
            STAFFS.freya.id,
            STAFFS.flor.id,
            STAFFS.gab.id,
            STAFFS.lins.id,
            STAFFS.lisa.id,
            STAFFS.sura.id,
            STAFFS.vict.id,
            STAFFS.manj.id,
            STAFFS.tina.id,
        ],
        ari: &[
            SERVICE_USERS.chan.id,
            SERVICE_USERS.gal.id,
            SERVICE_USERS.jed.id,
            SERVICE_USERS.jota.id,
            SERVICE_USERS.jen.id,
            SERVICE_USERS.julliet.id,
            SERVICE_USERS.joy.id,
            SERVICE_USERS.kay.id,
            SERVICE_USERS.mana.id,
            SERVICE_USERS.molly.id,
            SERVICE_USERS.mays.id,
            SERVICE_USERS.ray.id,
            SERVICE_USERS.rhia.id,
            SERVICE_USERS.sara.id,
            SERVICE_USERS.wade.id,
            SERVICE_USERS.evel.id,
            SERVICE_USERS.kevi.id,
            SERVICE_USERS.rama.id,
            STAFFS.bat.id,
            STAFFS.chid.id,
            STAFFS.dewa.id,
            STAFFS.dian.id,
            STAFFS.lyn.id,
            STAFFS.emma.id,
            STAFFS.freya.id,
            STAFFS.flor.id,
            STAFFS.gab.id,
            STAFFS.lins.id,
            STAFFS.lisa.id,
            STAFFS.sura.id,
            STAFFS.vict.id,
            STAFFS.manj.id,
            STAFFS.ambi.id,
            STAFFS.tina.id,
        ],
        bat: &[
            SERVICE_USERS.chan.id,
            SERVICE_USERS.gat.id,
            SERVICE_USERS.gal.id,
            SERVICE_USERS.jed.id,
            SERVICE_USERS.jota.id,
            SERVICE_USERS.jen.id,
            SERVICE_USERS.julliet.id,
            SERVICE_USERS.joy.id,
            SERVICE_USERS.kay.id,
            SERVICE_USERS.mana.id,
            SERVICE_USERS.molly.id,
            SERVICE_USERS.mays.id,
            SERVICE_USERS.ray.id,
            SERVICE_USERS.rhia.id,
            SERVICE_USERS.sara.id,
            SERVICE_USERS.wade.id,
            SERVICE_USERS.evel.id,
            SERVICE_USERS.kevi.id,
            SERVICE_USERS.rama.id,
            STAFFS.chid.id,
            STAFFS.dewa.id,
            STAFFS.dian.id,
            STAFFS.lyn.id,
            STAFFS.emma.id,
            STAFFS.freya.id,
            STAFFS.flor.id,
            STAFFS.gab.id,
            STAFFS.tina.id,
            STAFFS.lins.id,
            STAFFS.lisa.id,
            STAFFS.sura.id,
            STAFFS.vict.id,
            STAFFS.manj.id,
            STAFFS.ambi.id,
            STAFFS.ari.id,
        ],
        chid: &[
            STAFFS.dewa.id,
            STAFFS.dian.id,
            STAFFS.lyn.id,
            STAFFS.emma.id,
            STAFFS.freya.id,
            STAFFS.flor.id,
            STAFFS.gab.id,
            STAFFS.lins.id,
            STAFFS.lisa.id,
            STAFFS.sura.id,
            STAFFS.vict.id,
            STAFFS.manj.id,
            STAFFS.ambi.id,
            STAFFS.ari.id,
            STAFFS.bat.id,
            STAFFS.tina.id,
        ],
        dewa: &[
            SERVICE_USERS.chan.id,
            SERVICE_USERS.gal.id,
            SERVICE_USERS.jed.id,
            SERVICE_USERS.jota.id,
            SERVICE_USERS.jen.id,
            SERVICE_USERS.julliet.id,
            SERVICE_USERS.joy.id,
            SERVICE_USERS.kay.id,
            SERVICE_USERS.mana.id,
            SERVICE_USERS.molly.id,
            SERVICE_USERS.mays.id,
            SERVICE_USERS.ray.id,
            SERVICE_USERS.rhia.id,
            SERVICE_USERS.sara.id,
            SERVICE_USERS.wade.id,
            SERVICE_USERS.evel.id,
            SERVICE_USERS.kevi.id,
            SERVICE_USERS.rama.id,
            STAFFS.dian.id,
            STAFFS.lyn.id,
            STAFFS.emma.id,
            STAFFS.freya.id,
            STAFFS.flor.id,
            STAFFS.gab.id,
            STAFFS.lins.id,
            STAFFS.lisa.id,
            STAFFS.sura.id,
            STAFFS.vict.id,
            STAFFS.manj.id,
            STAFFS.ambi.id,
            STAFFS.ari.id,
            STAFFS.bat.id,
            STAFFS.chid.id,
            STAFFS.tina.id,
        ],
        dian: &[
            SERVICE_USERS.chan.id,
            SERVICE_USERS.gal.id,
            SERVICE_USERS.jed.id,
            SERVICE_USERS.jota.id,
            SERVICE_USERS.jen.id,
            SERVICE_USERS.julliet.id,
            SERVICE_USERS.joy.id,
            SERVICE_USERS.kay.id,
            SERVICE_USERS.mana.id,
            SERVICE_USERS.molly.id,
            SERVICE_USERS.mays.id,
            SERVICE_USERS.ray.id,
            SERVICE_USERS.rhia.id,
            SERVICE_USERS.sara.id,
            SERVICE_USERS.wade.id,
            SERVICE_USERS.evel.id,
            SERVICE_USERS.kevi.id,
            SERVICE_USERS.rama.id,
            STAFFS.lyn.id,
            STAFFS.emma.id,
            STAFFS.freya.id,
            STAFFS.flor.id,
            STAFFS.gab.id,
            STAFFS.lins.id,
            STAFFS.lisa.id,
            STAFFS.sura.id,
            STAFFS.vict.id,
            STAFFS.manj.id,
            STAFFS.ambi.id,
            STAFFS.ari.id,
            STAFFS.bat.id,
            STAFFS.chid.id,
            STAFFS.dewa.id,
            STAFFS.tina.id,
        ],
        lyn: &[
            SERVICE_USERS.chan.id,
            SERVICE_USERS.gat.id,
            SERVICE_USERS.gal.id,
            SERVICE_USERS.jed.id,
            SERVICE_USERS.jota.id,
            SERVICE_USERS.jen.id,
            SERVICE_USERS.julliet.id,
            SERVICE_USERS.joy.id,
            SERVICE_USERS.kay.id,
            SERVICE_USERS.mana.id,
            SERVICE_USERS.molly.id,
            SERVICE_USERS.mays.id,
            SERVICE_USERS.ray.id,
            SERVICE_USERS.rhia.id,
            SERVICE_USERS.sara.id,
            SERVICE_USERS.wade.id,
            SERVICE_USERS.evel.id,
            SERVICE_USERS.kevi.id,
            SERVICE_USERS.rama.id,
            STAFFS.emma.id,
            STAFFS.freya.id,
            STAFFS.flor.id,
            STAFFS.gab.id,
            STAFFS.tina.id,
            STAFFS.lins.id,
            STAFFS.lisa.id,
            STAFFS.sura.id,
            STAFFS.vict.id,
            STAFFS.manj.id,
            STAFFS.ambi.id,
            STAFFS.ari.id,
            STAFFS.bat.id,
            STAFFS.chid.id,
            STAFFS.dewa.id,
            STAFFS.dian.id,
        ],
        emma: &[
            SERVICE_USERS.chan.id,
            SERVICE_USERS.gal.id,
            SERVICE_USERS.jed.id,
            SERVICE_USERS.jota.id,
            SERVICE_USERS.jen.id,
            SERVICE_USERS.julliet.id,
            SERVICE_USERS.joy.id,
            SERVICE_USERS.kay.id,
            SERVICE_USERS.mana.id,
            SERVICE_USERS.molly.id,
            SERVICE_USERS.mays.id,
            SERVICE_USERS.ray.id,
            SERVICE_USERS.rhia.id,
            SERVICE_USERS.sara.id,
            SERVICE_USERS.wade.id,
            SERVICE_USERS.evel.id,
            SERVICE_USERS.kevi.id,
            SERVICE_USERS.rama.id,
            STAFFS.freya.id,
            STAFFS.flor.id,
            STAFFS.gab.id,
            STAFFS.lins.id,
            STAFFS.lisa.id,
            STAFFS.sura.id,
            STAFFS.vict.id,
            STAFFS.manj.id,
            STAFFS.ambi.id,
            STAFFS.ari.id,
            STAFFS.bat.id,
            STAFFS.chid.id,
            STAFFS.dewa.id,
            STAFFS.dian.id,
            STAFFS.lyn.id,
            STAFFS.tina.id,
        ],
        freya: &[
            SERVICE_USERS.chan.id,
            SERVICE_USERS.gal.id,
            SERVICE_USERS.jed.id,
            SERVICE_USERS.jota.id,
            SERVICE_USERS.jen.id,
            SERVICE_USERS.julliet.id,
            SERVICE_USERS.joy.id,
            SERVICE_USERS.kay.id,
            SERVICE_USERS.mana.id,
            SERVICE_USERS.molly.id,
            SERVICE_USERS.mays.id,
            SERVICE_USERS.ray.id,
            SERVICE_USERS.rhia.id,
            SERVICE_USERS.sara.id,
            SERVICE_USERS.wade.id,
            SERVICE_USERS.evel.id,
            SERVICE_USERS.kevi.id,
            SERVICE_USERS.rama.id,
            STAFFS.flor.id,
            STAFFS.gab.id,
            STAFFS.tina.id,
            STAFFS.lins.id,
            STAFFS.lisa.id,
            STAFFS.sura.id,
            STAFFS.vict.id,
            STAFFS.manj.id,
            STAFFS.ambi.id,
            STAFFS.ari.id,
            STAFFS.bat.id,
            STAFFS.chid.id,
            STAFFS.dewa.id,
            STAFFS.dian.id,
            STAFFS.lyn.id,
            STAFFS.emma.id,
        ],
        flor: &[
            SERVICE_USERS.chan.id,
            SERVICE_USERS.gal.id,
            SERVICE_USERS.jed.id,
            SERVICE_USERS.jota.id,
            SERVICE_USERS.jen.id,
            SERVICE_USERS.julliet.id,
            SERVICE_USERS.joy.id,
            SERVICE_USERS.kay.id,
            SERVICE_USERS.mana.id,
            SERVICE_USERS.molly.id,
            SERVICE_USERS.mays.id,
            SERVICE_USERS.ray.id,
            SERVICE_USERS.rhia.id,
            SERVICE_USERS.sara.id,
            SERVICE_USERS.wade.id,
            SERVICE_USERS.evel.id,
            SERVICE_USERS.kevi.id,
            SERVICE_USERS.rama.id,
            STAFFS.gab.id,
            STAFFS.lins.id,
            STAFFS.lisa.id,
            STAFFS.sura.id,
            STAFFS.vict.id,
            STAFFS.manj.id,
            STAFFS.ambi.id,
            STAFFS.ari.id,
            STAFFS.bat.id,
            STAFFS.chid.id,
            STAFFS.dewa.id,
            STAFFS.dian.id,
            STAFFS.lyn.id,
            STAFFS.emma.id,
            STAFFS.freya.id,
            STAFFS.tina.id,
        ],
        gab: &[
            SERVICE_USERS.chan.id,
            SERVICE_USERS.gal.id,
            SERVICE_USERS.jed.id,
            SERVICE_USERS.jota.id,
            SERVICE_USERS.jen.id,
            SERVICE_USERS.julliet.id,
            SERVICE_USERS.joy.id,
            SERVICE_USERS.kay.id,
            SERVICE_USERS.mana.id,
            SERVICE_USERS.molly.id,
            SERVICE_USERS.mays.id,
            SERVICE_USERS.ray.id,
            SERVICE_USERS.rhia.id,
            SERVICE_USERS.sara.id,
            SERVICE_USERS.wade.id,
            SERVICE_USERS.evel.id,
            SERVICE_USERS.kevi.id,
            SERVICE_USERS.rama.id,
            STAFFS.lins.id,
            STAFFS.lisa.id,
            STAFFS.sura.id,
            STAFFS.vict.id,
            STAFFS.manj.id,
            STAFFS.ambi.id,
            STAFFS.ari.id,
            STAFFS.bat.id,
            STAFFS.chid.id,
            STAFFS.dewa.id,
            STAFFS.dian.id,
            STAFFS.lyn.id,
            STAFFS.emma.id,
            STAFFS.freya.id,
            STAFFS.flor.id,
            STAFFS.tina.id,
        ],
        tina: &[
            SERVICE_USERS.jed.id,
            SERVICE_USERS.jen.id,
            SERVICE_USERS.wade.id,
            SERVICE_USERS.kevi.id,
            SERVICE_USERS.julliet.slot(MONDAY, MORNING),
            SERVICE_USERS.julliet.slot(MONDAY, LUNCH),
            SERVICE_USERS.julliet.slot(MONDAY, TEA),
            SERVICE_USERS.julliet.slot(MONDAY, EVENING),
            SERVICE_USERS.julliet.slot(TUESDAY, MORNING),
            SERVICE_USERS.julliet.slot(TUESDAY, LUNCH),
            SERVICE_USERS.julliet.slot(TUESDAY, TEA),
            SERVICE_USERS.julliet.slot(TUESDAY, EVENING),
            SERVICE_USERS.julliet.slot(WEDNESDAY, MORNING),
            SERVICE_USERS.julliet.slot(WEDNESDAY, LUNCH),
            SERVICE_USERS.julliet.slot(WEDNESDAY, TEA),
            SERVICE_USERS.julliet.slot(WEDNESDAY, EVENING),
            SERVICE_USERS.julliet.slot(THURSDAY, MORNING),
            SERVICE_USERS.julliet.slot(THURSDAY, LUNCH),
            SERVICE_USERS.julliet.slot(THURSDAY, TEA),
            SERVICE_USERS.julliet.slot(THURSDAY, EVENING),
            SERVICE_USERS.julliet.slot(FRIDAY, MORNING),
            SERVICE_USERS.julliet.slot(FRIDAY, LUNCH),
            SERVICE_USERS.julliet.slot(FRIDAY, TEA),
            SERVICE_USERS.julliet.slot(FRIDAY, EVENING),
            SERVICE_USERS.julliet.slot(SATURDAY, MORNING),
            SERVICE_USERS.julliet.slot(SATURDAY, LUNCH),
            SERVICE_USERS.julliet.slot(SATURDAY, TEA),
            SERVICE_USERS.julliet.slot(SATURDAY, EVENING),
            SERVICE_USERS.julliet.slot(SUNDAY, MORNING),
            SERVICE_USERS.julliet.slot(SUNDAY, LUNCH),
            SERVICE_USERS.julliet.slot(SUNDAY, TEA),
            SERVICE_USERS.julliet.slot(SUNDAY, EVENING),
            SERVICE_USERS.kay.slot(MONDAY, MORNING),
            SERVICE_USERS.kay.slot(TUESDAY, MORNING),
            SERVICE_USERS.kay.slot(WEDNESDAY, MORNING),
            SERVICE_USERS.kay.slot(THURSDAY, MORNING),
            SERVICE_USERS.kay.slot(FRIDAY, MORNING),
            SERVICE_USERS.kay.slot(SATURDAY, MORNING),
            SERVICE_USERS.kay.slot(SUNDAY, MORNING),
            STAFFS.dian.id,
            STAFFS.lins.id,
            STAFFS.manj.id,
            STAFFS.ambi.id,
            STAFFS.ari.id,
            STAFFS.bat.id,
            STAFFS.chid.id,
            STAFFS.dewa.id,
            STAFFS.lyn.id,
            STAFFS.emma.id,
            STAFFS.freya.id,
            STAFFS.flor.id,
            STAFFS.gab.id,
            STAFFS.lisa.id,
            STAFFS.vict.id,
        ],
        lins: &[
            SERVICE_USERS.chan.id,
            SERVICE_USERS.gal.id,
            SERVICE_USERS.jed.id,
            SERVICE_USERS.jota.id,
            SERVICE_USERS.jen.id,
            SERVICE_USERS.julliet.id,
            SERVICE_USERS.joy.id,
            SERVICE_USERS.kay.id,
            SERVICE_USERS.mana.id,
            SERVICE_USERS.molly.id,
            SERVICE_USERS.mays.id,
            SERVICE_USERS.ray.id,
            SERVICE_USERS.rhia.id,
            SERVICE_USERS.sara.id,
            SERVICE_USERS.wade.id,
            SERVICE_USERS.evel.id,
            SERVICE_USERS.kevi.id,
            SERVICE_USERS.rama.id,
            STAFFS.lisa.id,
            STAFFS.sura.id,
            STAFFS.vict.id,
            STAFFS.manj.id,
            STAFFS.ambi.id,
            STAFFS.ari.id,
            STAFFS.bat.id,
            STAFFS.chid.id,
            STAFFS.dewa.id,
            STAFFS.dian.id,
            STAFFS.lyn.id,
            STAFFS.emma.id,
            STAFFS.freya.id,
            STAFFS.flor.id,
            STAFFS.gab.id,
            STAFFS.tina.id,
        ],
        lisa: &[
            SERVICE_USERS.gal.id,
            SERVICE_USERS.jed.id,
            SERVICE_USERS.jota.id,
            SERVICE_USERS.jen.id,
            SERVICE_USERS.julliet.id,
            SERVICE_USERS.joy.id,
            SERVICE_USERS.kay.id,
            SERVICE_USERS.mana.id,
            SERVICE_USERS.molly.id,
            SERVICE_USERS.mays.id,
            SERVICE_USERS.ray.id,
            SERVICE_USERS.rhia.id,
            SERVICE_USERS.sara.id,
            SERVICE_USERS.wade.id,
            SERVICE_USERS.evel.id,
            SERVICE_USERS.kevi.id,
            STAFFS.sura.id,
            STAFFS.vict.id,
            STAFFS.manj.id,
            STAFFS.ambi.id,
            STAFFS.ari.id,
            STAFFS.bat.id,
            STAFFS.chid.id,
            STAFFS.dewa.id,
            STAFFS.dian.id,
            STAFFS.lyn.id,
            STAFFS.emma.id,
            STAFFS.freya.id,
            STAFFS.flor.id,
            STAFFS.gab.id,
            STAFFS.tina.id,
            STAFFS.lins.id,
        ],
        sura: &[
            SERVICE_USERS.chan.id,
            SERVICE_USERS.gal.id,
            SERVICE_USERS.jed.id,
            SERVICE_USERS.jota.id,
            SERVICE_USERS.jen.id,
            SERVICE_USERS.julliet.id,
            SERVICE_USERS.joy.id,
            SERVICE_USERS.kay.id,
            SERVICE_USERS.mana.id,
            SERVICE_USERS.molly.id,
            SERVICE_USERS.mays.id,
            SERVICE_USERS.ray.id,
            SERVICE_USERS.rhia.id,
            SERVICE_USERS.sara.id,
            SERVICE_USERS.wade.id,
            SERVICE_USERS.evel.id,
            SERVICE_USERS.kevi.id,
            SERVICE_USERS.rama.id,
            STAFFS.vict.id,
            STAFFS.manj.id,
            STAFFS.ambi.id,
            STAFFS.ari.id,
            STAFFS.bat.id,
            STAFFS.chid.id,
            STAFFS.dewa.id,
            STAFFS.dian.id,
            STAFFS.lyn.id,
            STAFFS.emma.id,
            STAFFS.freya.id,
            STAFFS.flor.id,
            STAFFS.gab.id,
            STAFFS.lins.id,
            STAFFS.lisa.id,
        ],
        vict: &[
            SERVICE_USERS.chan.id,
            SERVICE_USERS.gal.id,
            SERVICE_USERS.jed.id,
            SERVICE_USERS.jota.id,
            SERVICE_USERS.jen.id,
            SERVICE_USERS.julliet.id,
            SERVICE_USERS.joy.id,
            SERVICE_USERS.kay.id,
            SERVICE_USERS.mana.id,
            SERVICE_USERS.molly.id,
            SERVICE_USERS.mays.id,
            SERVICE_USERS.ray.id,
            SERVICE_USERS.rhia.id,
            SERVICE_USERS.sara.id,
            SERVICE_USERS.wade.id,
            SERVICE_USERS.evel.id,
            SERVICE_USERS.kevi.id,
            SERVICE_USERS.rama.id,
            STAFFS.manj.id,
            STAFFS.ambi.id,
            STAFFS.ari.id,
            STAFFS.bat.id,
            STAFFS.chid.id,
            STAFFS.dewa.id,
            STAFFS.dian.id,
            STAFFS.lyn.id,
            STAFFS.emma.id,
            STAFFS.freya.id,
            STAFFS.flor.id,
            STAFFS.gab.id,
            STAFFS.tina.id,
            STAFFS.lins.id,
            STAFFS.lisa.id,
            STAFFS.sura.id,
        ],
        manj: &[
            SERVICE_USERS.chan.id,
            SERVICE_USERS.gal.id,
            SERVICE_USERS.jed.id,
            SERVICE_USERS.jota.id,
            SERVICE_USERS.jen.id,
            SERVICE_USERS.julliet.id,
            SERVICE_USERS.joy.id,
            SERVICE_USERS.kay.id,
            SERVICE_USERS.mana.id,
            SERVICE_USERS.molly.id,
            SERVICE_USERS.mays.id,
            SERVICE_USERS.ray.id,
            SERVICE_USERS.rhia.id,
            SERVICE_USERS.sara.id,
            SERVICE_USERS.wade.id,
            SERVICE_USERS.evel.id,
            SERVICE_USERS.kevi.id,
            SERVICE_USERS.rama.id,
            STAFFS.ambi.id,
            STAFFS.ari.id,
            STAFFS.bat.id,
            STAFFS.chid.id,
            STAFFS.dewa.id,
            STAFFS.dian.id,
            STAFFS.lyn.id,
            STAFFS.emma.id,
            STAFFS.freya.id,
            STAFFS.flor.id,
            STAFFS.gab.id,
            STAFFS.tina.id,
            STAFFS.lins.id,
            STAFFS.lisa.id,
            STAFFS.sura.id,
            STAFFS.vict.id,
        ],
    };

    #[derive(Debug)]
    pub struct Travel {
        /// The user id of the person the journey starts from.
        pub from_user_id: u64,
        /// The user id of the person the journey ends at.
        pub to_user_id: u64,
        /// Minutes by car. 0 = none.
        pub car: u8,
        /// Minutes by bike. 0 = none.
        pub bike: u8,
        /// Minutes on foot. 0 = none.
        pub walk: u8,
        /// Minutes by public transport. 0 = none.
        pub transit: u8,
    }

    #[derive(Debug)]
    pub struct Travels {
        pub ambi: &'static [Travel],
        pub ari: &'static [Travel],
        pub bat: &'static [Travel],
        pub dewa: &'static [Travel],
        pub dian: &'static [Travel],
        pub lyn: &'static [Travel],
        pub emma: &'static [Travel],
        pub freya: &'static [Travel],
        pub flor: &'static [Travel],
        pub gab: &'static [Travel],
        pub tina: &'static [Travel],
        pub lins: &'static [Travel],
        pub lisa: &'static [Travel],
        pub sura: &'static [Travel],
        pub vict: &'static [Travel],
        pub manj: &'static [Travel],
        pub chan: &'static [Travel],
        pub gat: &'static [Travel],
        pub gal: &'static [Travel],
        pub jed: &'static [Travel],
        pub jota: &'static [Travel],
        pub jen: &'static [Travel],
        pub julliet: &'static [Travel],
        pub joy: &'static [Travel],
        pub kay: &'static [Travel],
        pub mana: &'static [Travel],
        pub ray: &'static [Travel],
        pub rhia: &'static [Travel],
        pub sara: &'static [Travel],
        pub wade: &'static [Travel],
        pub evel: &'static [Travel],
        pub kevi: &'static [Travel],
        pub rama: &'static [Travel],
        pub molly: &'static [Travel],
        pub mays: &'static [Travel],
    }

    /// Every journey the solver uses, the same on every day, by the person it starts from: a carer to a service user, and a service user to a service user.
    pub const TRAVELS: Travels = Travels {
        ambi: &[
            Travel { from_user_id: STAFFS.ambi.id, to_user_id: SERVICE_USERS.chan.id, car: 8, bike: 25, walk: 61, transit: 42 },
            Travel { from_user_id: STAFFS.ambi.id, to_user_id: SERVICE_USERS.gat.id, car: 11, bike: 37, walk: 0, transit: 39 },
            Travel { from_user_id: STAFFS.ambi.id, to_user_id: SERVICE_USERS.gal.id, car: 14, bike: 59, walk: 0, transit: 69 },
            Travel { from_user_id: STAFFS.ambi.id, to_user_id: SERVICE_USERS.jed.id, car: 14, bike: 55, walk: 0, transit: 75 },
            Travel { from_user_id: STAFFS.ambi.id, to_user_id: SERVICE_USERS.jota.id, car: 14, bike: 56, walk: 0, transit: 75 },
            Travel { from_user_id: STAFFS.ambi.id, to_user_id: SERVICE_USERS.jen.id, car: 11, bike: 38, walk: 0, transit: 60 },
            Travel { from_user_id: STAFFS.ambi.id, to_user_id: SERVICE_USERS.julliet.id, car: 9, bike: 29, walk: 88, transit: 32 },
            Travel { from_user_id: STAFFS.ambi.id, to_user_id: SERVICE_USERS.joy.id, car: 13, bike: 38, walk: 0, transit: 78 },
            Travel { from_user_id: STAFFS.ambi.id, to_user_id: SERVICE_USERS.kay.id, car: 13, bike: 62, walk: 0, transit: 79 },
            Travel { from_user_id: STAFFS.ambi.id, to_user_id: SERVICE_USERS.mana.id, car: 12, bike: 64, walk: 0, transit: 75 },
            Travel { from_user_id: STAFFS.ambi.id, to_user_id: SERVICE_USERS.ray.id, car: 13, bike: 62, walk: 0, transit: 62 },
            Travel { from_user_id: STAFFS.ambi.id, to_user_id: SERVICE_USERS.rhia.id, car: 10, bike: 32, walk: 0, transit: 36 },
            Travel { from_user_id: STAFFS.ambi.id, to_user_id: SERVICE_USERS.sara.id, car: 14, bike: 60, walk: 0, transit: 68 },
            Travel { from_user_id: STAFFS.ambi.id, to_user_id: SERVICE_USERS.wade.id, car: 6, bike: 21, walk: 64, transit: 35 },
            Travel { from_user_id: STAFFS.ambi.id, to_user_id: SERVICE_USERS.evel.id, car: 14, bike: 47, walk: 0, transit: 81 },
            Travel { from_user_id: STAFFS.ambi.id, to_user_id: SERVICE_USERS.kevi.id, car: 15, bike: 47, walk: 0, transit: 47 },
            Travel { from_user_id: STAFFS.ambi.id, to_user_id: SERVICE_USERS.rama.id, car: 10, bike: 33, walk: 0, transit: 58 },
        ],
        ari: &[
            Travel { from_user_id: STAFFS.ari.id, to_user_id: SERVICE_USERS.chan.id, car: 12, bike: 43, walk: 0, transit: 82 },
            Travel { from_user_id: STAFFS.ari.id, to_user_id: SERVICE_USERS.gat.id, car: 10, bike: 35, walk: 0, transit: 61 },
            Travel { from_user_id: STAFFS.ari.id, to_user_id: SERVICE_USERS.gal.id, car: 8, bike: 29, walk: 0, transit: 41 },
            Travel { from_user_id: STAFFS.ari.id, to_user_id: SERVICE_USERS.jed.id, car: 3, bike: 10, walk: 24, transit: 29 },
            Travel { from_user_id: STAFFS.ari.id, to_user_id: SERVICE_USERS.jota.id, car: 4, bike: 10, walk: 25, transit: 27 },
            Travel { from_user_id: STAFFS.ari.id, to_user_id: SERVICE_USERS.jen.id, car: 7, bike: 24, walk: 76, transit: 37 },
            Travel { from_user_id: STAFFS.ari.id, to_user_id: SERVICE_USERS.julliet.id, car: 11, bike: 41, walk: 0, transit: 66 },
            Travel { from_user_id: STAFFS.ari.id, to_user_id: SERVICE_USERS.joy.id, car: 10, bike: 29, walk: 85, transit: 71 },
            Travel { from_user_id: STAFFS.ari.id, to_user_id: SERVICE_USERS.kay.id, car: 4, bike: 10, walk: 30, transit: 27 },
            Travel { from_user_id: STAFFS.ari.id, to_user_id: SERVICE_USERS.mana.id, car: 3, bike: 12, walk: 37, transit: 22 },
            Travel { from_user_id: STAFFS.ari.id, to_user_id: SERVICE_USERS.ray.id, car: 7, bike: 36, walk: 0, transit: 38 },
            Travel { from_user_id: STAFFS.ari.id, to_user_id: SERVICE_USERS.rhia.id, car: 19, bike: 88, walk: 0, transit: 82 },
            Travel { from_user_id: STAFFS.ari.id, to_user_id: SERVICE_USERS.sara.id, car: 9, bike: 29, walk: 0, transit: 39 },
            Travel { from_user_id: STAFFS.ari.id, to_user_id: SERVICE_USERS.wade.id, car: 15, bike: 48, walk: 0, transit: 75 },
            Travel { from_user_id: STAFFS.ari.id, to_user_id: SERVICE_USERS.evel.id, car: 4, bike: 13, walk: 31, transit: 36 },
            Travel { from_user_id: STAFFS.ari.id, to_user_id: SERVICE_USERS.kevi.id, car: 12, bike: 40, walk: 0, transit: 63 },
            Travel { from_user_id: STAFFS.ari.id, to_user_id: SERVICE_USERS.rama.id, car: 15, bike: 52, walk: 0, transit: 81 },
        ],
        bat: &[
            Travel { from_user_id: STAFFS.bat.id, to_user_id: SERVICE_USERS.chan.id, car: 13, bike: 49, walk: 0, transit: 76 },
            Travel { from_user_id: STAFFS.bat.id, to_user_id: SERVICE_USERS.gat.id, car: 10, bike: 41, walk: 0, transit: 53 },
            Travel { from_user_id: STAFFS.bat.id, to_user_id: SERVICE_USERS.gal.id, car: 9, bike: 36, walk: 0, transit: 43 },
            Travel { from_user_id: STAFFS.bat.id, to_user_id: SERVICE_USERS.jed.id, car: 4, bike: 17, walk: 51, transit: 25 },
            Travel { from_user_id: STAFFS.bat.id, to_user_id: SERVICE_USERS.jota.id, car: 4, bike: 17, walk: 52, transit: 26 },
            Travel { from_user_id: STAFFS.bat.id, to_user_id: SERVICE_USERS.jen.id, car: 7, bike: 30, walk: 79, transit: 28 },
            Travel { from_user_id: STAFFS.bat.id, to_user_id: SERVICE_USERS.julliet.id, car: 12, bike: 47, walk: 0, transit: 57 },
            Travel { from_user_id: STAFFS.bat.id, to_user_id: SERVICE_USERS.joy.id, car: 10, bike: 36, walk: 0, transit: 65 },
            Travel { from_user_id: STAFFS.bat.id, to_user_id: SERVICE_USERS.kay.id, car: 2, bike: 5, walk: 15, transit: 13 },
            Travel { from_user_id: STAFFS.bat.id, to_user_id: SERVICE_USERS.mana.id, car: 1, bike: 3, walk: 10, transit: 8 },
            Travel { from_user_id: STAFFS.bat.id, to_user_id: SERVICE_USERS.ray.id, car: 8, bike: 44, walk: 0, transit: 39 },
            Travel { from_user_id: STAFFS.bat.id, to_user_id: SERVICE_USERS.rhia.id, car: 18, bike: 0, walk: 0, transit: 84 },
            Travel { from_user_id: STAFFS.bat.id, to_user_id: SERVICE_USERS.sara.id, car: 9, bike: 36, walk: 0, transit: 41 },
            Travel { from_user_id: STAFFS.bat.id, to_user_id: SERVICE_USERS.wade.id, car: 14, bike: 54, walk: 0, transit: 68 },
            Travel { from_user_id: STAFFS.bat.id, to_user_id: SERVICE_USERS.evel.id, car: 4, bike: 20, walk: 57, transit: 31 },
            Travel { from_user_id: STAFFS.bat.id, to_user_id: SERVICE_USERS.kevi.id, car: 12, bike: 46, walk: 0, transit: 55 },
            Travel { from_user_id: STAFFS.bat.id, to_user_id: SERVICE_USERS.rama.id, car: 16, bike: 58, walk: 0, transit: 80 },
        ],
        dewa: &[
            Travel { from_user_id: STAFFS.dewa.id, to_user_id: SERVICE_USERS.chan.id, car: 8, bike: 25, walk: 65, transit: 36 },
            Travel { from_user_id: STAFFS.dewa.id, to_user_id: SERVICE_USERS.gat.id, car: 12, bike: 37, walk: 0, transit: 33 },
            Travel { from_user_id: STAFFS.dewa.id, to_user_id: SERVICE_USERS.gal.id, car: 15, bike: 63, walk: 0, transit: 72 },
            Travel { from_user_id: STAFFS.dewa.id, to_user_id: SERVICE_USERS.jed.id, car: 15, bike: 60, walk: 0, transit: 76 },
            Travel { from_user_id: STAFFS.dewa.id, to_user_id: SERVICE_USERS.jota.id, car: 15, bike: 60, walk: 0, transit: 76 },
            Travel { from_user_id: STAFFS.dewa.id, to_user_id: SERVICE_USERS.jen.id, car: 12, bike: 42, walk: 0, transit: 55 },
            Travel { from_user_id: STAFFS.dewa.id, to_user_id: SERVICE_USERS.julliet.id, car: 9, bike: 29, walk: 0, transit: 26 },
            Travel { from_user_id: STAFFS.dewa.id, to_user_id: SERVICE_USERS.joy.id, car: 14, bike: 43, walk: 0, transit: 80 },
            Travel { from_user_id: STAFFS.dewa.id, to_user_id: SERVICE_USERS.kay.id, car: 15, bike: 66, walk: 0, transit: 76 },
            Travel { from_user_id: STAFFS.dewa.id, to_user_id: SERVICE_USERS.mana.id, car: 13, bike: 68, walk: 0, transit: 70 },
            Travel { from_user_id: STAFFS.dewa.id, to_user_id: SERVICE_USERS.ray.id, car: 14, bike: 66, walk: 0, transit: 64 },
            Travel { from_user_id: STAFFS.dewa.id, to_user_id: SERVICE_USERS.rhia.id, car: 10, bike: 32, walk: 83, transit: 36 },
            Travel { from_user_id: STAFFS.dewa.id, to_user_id: SERVICE_USERS.sara.id, car: 15, bike: 64, walk: 0, transit: 71 },
            Travel { from_user_id: STAFFS.dewa.id, to_user_id: SERVICE_USERS.wade.id, car: 6, bike: 21, walk: 68, transit: 29 },
            Travel { from_user_id: STAFFS.dewa.id, to_user_id: SERVICE_USERS.evel.id, car: 15, bike: 52, walk: 0, transit: 83 },
            Travel { from_user_id: STAFFS.dewa.id, to_user_id: SERVICE_USERS.kevi.id, car: 15, bike: 46, walk: 0, transit: 41 },
            Travel { from_user_id: STAFFS.dewa.id, to_user_id: SERVICE_USERS.rama.id, car: 10, bike: 32, walk: 0, transit: 53 },
        ],
        dian: &[
            Travel { from_user_id: STAFFS.dian.id, to_user_id: SERVICE_USERS.chan.id, car: 12, bike: 36, walk: 0, transit: 51 },
            Travel { from_user_id: STAFFS.dian.id, to_user_id: SERVICE_USERS.gat.id, car: 9, bike: 26, walk: 82, transit: 31 },
            Travel { from_user_id: STAFFS.dian.id, to_user_id: SERVICE_USERS.gal.id, car: 20, bike: 72, walk: 0, transit: 82 },
            Travel { from_user_id: STAFFS.dian.id, to_user_id: SERVICE_USERS.jed.id, car: 15, bike: 55, walk: 0, transit: 71 },
            Travel { from_user_id: STAFFS.dian.id, to_user_id: SERVICE_USERS.jota.id, car: 16, bike: 55, walk: 0, transit: 71 },
            Travel { from_user_id: STAFFS.dian.id, to_user_id: SERVICE_USERS.jen.id, car: 12, bike: 32, walk: 0, transit: 46 },
            Travel { from_user_id: STAFFS.dian.id, to_user_id: SERVICE_USERS.julliet.id, car: 9, bike: 29, walk: 0, transit: 33 },
            Travel { from_user_id: STAFFS.dian.id, to_user_id: SERVICE_USERS.joy.id, car: 16, bike: 49, walk: 0, transit: 75 },
            Travel { from_user_id: STAFFS.dian.id, to_user_id: SERVICE_USERS.kay.id, car: 16, bike: 53, walk: 0, transit: 65 },
            Travel { from_user_id: STAFFS.dian.id, to_user_id: SERVICE_USERS.mana.id, car: 15, bike: 55, walk: 0, transit: 60 },
            Travel { from_user_id: STAFFS.dian.id, to_user_id: SERVICE_USERS.ray.id, car: 19, bike: 80, walk: 0, transit: 78 },
            Travel { from_user_id: STAFFS.dian.id, to_user_id: SERVICE_USERS.rhia.id, car: 21, bike: 73, walk: 0, transit: 76 },
            Travel { from_user_id: STAFFS.dian.id, to_user_id: SERVICE_USERS.sara.id, car: 21, bike: 72, walk: 0, transit: 80 },
            Travel { from_user_id: STAFFS.dian.id, to_user_id: SERVICE_USERS.wade.id, car: 12, bike: 39, walk: 0, transit: 43 },
            Travel { from_user_id: STAFFS.dian.id, to_user_id: SERVICE_USERS.evel.id, car: 14, bike: 47, walk: 0, transit: 76 },
            Travel { from_user_id: STAFFS.dian.id, to_user_id: SERVICE_USERS.kevi.id, car: 5, bike: 15, walk: 48, transit: 28 },
            Travel { from_user_id: STAFFS.dian.id, to_user_id: SERVICE_USERS.rama.id, car: 8, bike: 32, walk: 0, transit: 58 },
        ],
        lyn: &[
            Travel { from_user_id: STAFFS.lyn.id, to_user_id: SERVICE_USERS.chan.id, car: 11, bike: 38, walk: 0, transit: 81 },
            Travel { from_user_id: STAFFS.lyn.id, to_user_id: SERVICE_USERS.gat.id, car: 8, bike: 29, walk: 0, transit: 60 },
            Travel { from_user_id: STAFFS.lyn.id, to_user_id: SERVICE_USERS.gal.id, car: 8, bike: 31, walk: 0, transit: 44 },
            Travel { from_user_id: STAFFS.lyn.id, to_user_id: SERVICE_USERS.jed.id, car: 3, bike: 12, walk: 34, transit: 28 },
            Travel { from_user_id: STAFFS.lyn.id, to_user_id: SERVICE_USERS.jota.id, car: 3, bike: 12, walk: 35, transit: 28 },
            Travel { from_user_id: STAFFS.lyn.id, to_user_id: SERVICE_USERS.jen.id, car: 5, bike: 18, walk: 58, transit: 34 },
            Travel { from_user_id: STAFFS.lyn.id, to_user_id: SERVICE_USERS.julliet.id, car: 10, bike: 36, walk: 0, transit: 64 },
            Travel { from_user_id: STAFFS.lyn.id, to_user_id: SERVICE_USERS.joy.id, car: 9, bike: 29, walk: 88, transit: 70 },
            Travel { from_user_id: STAFFS.lyn.id, to_user_id: SERVICE_USERS.kay.id, car: 4, bike: 9, walk: 30, transit: 29 },
            Travel { from_user_id: STAFFS.lyn.id, to_user_id: SERVICE_USERS.mana.id, car: 3, bike: 11, walk: 30, transit: 24 },
            Travel { from_user_id: STAFFS.lyn.id, to_user_id: SERVICE_USERS.ray.id, car: 7, bike: 39, walk: 0, transit: 41 },
            Travel { from_user_id: STAFFS.lyn.id, to_user_id: SERVICE_USERS.rhia.id, car: 20, bike: 82, walk: 0, transit: 81 },
            Travel { from_user_id: STAFFS.lyn.id, to_user_id: SERVICE_USERS.sara.id, car: 8, bike: 31, walk: 0, transit: 42 },
            Travel { from_user_id: STAFFS.lyn.id, to_user_id: SERVICE_USERS.wade.id, car: 13, bike: 43, walk: 0, transit: 73 },
            Travel { from_user_id: STAFFS.lyn.id, to_user_id: SERVICE_USERS.evel.id, car: 3, bike: 13, walk: 40, transit: 35 },
            Travel { from_user_id: STAFFS.lyn.id, to_user_id: SERVICE_USERS.kevi.id, car: 11, bike: 35, walk: 0, transit: 62 },
            Travel { from_user_id: STAFFS.lyn.id, to_user_id: SERVICE_USERS.rama.id, car: 14, bike: 47, walk: 0, transit: 84 },
        ],
        emma: &[
            Travel { from_user_id: STAFFS.emma.id, to_user_id: SERVICE_USERS.chan.id, car: 14, bike: 47, walk: 0, transit: 85 },
            Travel { from_user_id: STAFFS.emma.id, to_user_id: SERVICE_USERS.gat.id, car: 11, bike: 38, walk: 0, transit: 68 },
            Travel { from_user_id: STAFFS.emma.id, to_user_id: SERVICE_USERS.gal.id, car: 10, bike: 43, walk: 0, transit: 58 },
            Travel { from_user_id: STAFFS.emma.id, to_user_id: SERVICE_USERS.jed.id, car: 5, bike: 24, walk: 70, transit: 38 },
            Travel { from_user_id: STAFFS.emma.id, to_user_id: SERVICE_USERS.jota.id, car: 5, bike: 24, walk: 71, transit: 39 },
            Travel { from_user_id: STAFFS.emma.id, to_user_id: SERVICE_USERS.jen.id, car: 9, bike: 30, walk: 0, transit: 44 },
            Travel { from_user_id: STAFFS.emma.id, to_user_id: SERVICE_USERS.julliet.id, car: 13, bike: 45, walk: 0, transit: 72 },
            Travel { from_user_id: STAFFS.emma.id, to_user_id: SERVICE_USERS.joy.id, car: 12, bike: 41, walk: 0, transit: 77 },
            Travel { from_user_id: STAFFS.emma.id, to_user_id: SERVICE_USERS.kay.id, car: 5, bike: 21, walk: 40, transit: 32 },
            Travel { from_user_id: STAFFS.emma.id, to_user_id: SERVICE_USERS.mana.id, car: 4, bike: 23, walk: 34, transit: 27 },
            Travel { from_user_id: STAFFS.emma.id, to_user_id: SERVICE_USERS.ray.id, car: 9, bike: 51, walk: 0, transit: 54 },
            Travel { from_user_id: STAFFS.emma.id, to_user_id: SERVICE_USERS.rhia.id, car: 20, bike: 0, walk: 0, transit: 89 },
            Travel { from_user_id: STAFFS.emma.id, to_user_id: SERVICE_USERS.sara.id, car: 10, bike: 43, walk: 0, transit: 56 },
            Travel { from_user_id: STAFFS.emma.id, to_user_id: SERVICE_USERS.wade.id, car: 15, bike: 52, walk: 0, transit: 81 },
            Travel { from_user_id: STAFFS.emma.id, to_user_id: SERVICE_USERS.evel.id, car: 5, bike: 25, walk: 76, transit: 42 },
            Travel { from_user_id: STAFFS.emma.id, to_user_id: SERVICE_USERS.kevi.id, car: 14, bike: 43, walk: 0, transit: 70 },
            Travel { from_user_id: STAFFS.emma.id, to_user_id: SERVICE_USERS.rama.id, car: 17, bike: 55, walk: 0, transit: 78 },
        ],
        freya: &[
            Travel { from_user_id: STAFFS.freya.id, to_user_id: SERVICE_USERS.chan.id, car: 6, bike: 20, walk: 64, transit: 36 },
            Travel { from_user_id: STAFFS.freya.id, to_user_id: SERVICE_USERS.gat.id, car: 3, bike: 9, walk: 29, transit: 15 },
            Travel { from_user_id: STAFFS.freya.id, to_user_id: SERVICE_USERS.gal.id, car: 15, bike: 56, walk: 0, transit: 59 },
            Travel { from_user_id: STAFFS.freya.id, to_user_id: SERVICE_USERS.jed.id, car: 10, bike: 38, walk: 0, transit: 49 },
            Travel { from_user_id: STAFFS.freya.id, to_user_id: SERVICE_USERS.jota.id, car: 10, bike: 38, walk: 0, transit: 49 },
            Travel { from_user_id: STAFFS.freya.id, to_user_id: SERVICE_USERS.jen.id, car: 6, bike: 15, walk: 49, transit: 25 },
            Travel { from_user_id: STAFFS.freya.id, to_user_id: SERVICE_USERS.julliet.id, car: 5, bike: 16, walk: 50, transit: 18 },
            Travel { from_user_id: STAFFS.freya.id, to_user_id: SERVICE_USERS.joy.id, car: 11, bike: 33, walk: 0, transit: 48 },
            Travel { from_user_id: STAFFS.freya.id, to_user_id: SERVICE_USERS.kay.id, car: 10, bike: 36, walk: 0, transit: 45 },
            Travel { from_user_id: STAFFS.freya.id, to_user_id: SERVICE_USERS.mana.id, car: 10, bike: 38, walk: 0, transit: 40 },
            Travel { from_user_id: STAFFS.freya.id, to_user_id: SERVICE_USERS.ray.id, car: 14, bike: 64, walk: 0, transit: 55 },
            Travel { from_user_id: STAFFS.freya.id, to_user_id: SERVICE_USERS.rhia.id, car: 19, bike: 62, walk: 0, transit: 61 },
            Travel { from_user_id: STAFFS.freya.id, to_user_id: SERVICE_USERS.sara.id, car: 15, bike: 56, walk: 0, transit: 58 },
            Travel { from_user_id: STAFFS.freya.id, to_user_id: SERVICE_USERS.wade.id, car: 9, bike: 24, walk: 75, transit: 28 },
            Travel { from_user_id: STAFFS.freya.id, to_user_id: SERVICE_USERS.evel.id, car: 8, bike: 30, walk: 0, transit: 54 },
            Travel { from_user_id: STAFFS.freya.id, to_user_id: SERVICE_USERS.kevi.id, car: 3, bike: 8, walk: 26, transit: 15 },
            Travel { from_user_id: STAFFS.freya.id, to_user_id: SERVICE_USERS.rama.id, car: 7, bike: 22, walk: 67, transit: 47 },
        ],
        flor: &[
            Travel { from_user_id: STAFFS.flor.id, to_user_id: SERVICE_USERS.chan.id, car: 79, bike: 0, walk: 0, transit: 0 },
            Travel { from_user_id: STAFFS.flor.id, to_user_id: SERVICE_USERS.gat.id, car: 77, bike: 0, walk: 0, transit: 0 },
            Travel { from_user_id: STAFFS.flor.id, to_user_id: SERVICE_USERS.gal.id, car: 75, bike: 0, walk: 0, transit: 0 },
            Travel { from_user_id: STAFFS.flor.id, to_user_id: SERVICE_USERS.jed.id, car: 76, bike: 0, walk: 0, transit: 0 },
            Travel { from_user_id: STAFFS.flor.id, to_user_id: SERVICE_USERS.jota.id, car: 77, bike: 0, walk: 0, transit: 0 },
            Travel { from_user_id: STAFFS.flor.id, to_user_id: SERVICE_USERS.jen.id, car: 82, bike: 0, walk: 0, transit: 0 },
            Travel { from_user_id: STAFFS.flor.id, to_user_id: SERVICE_USERS.julliet.id, car: 77, bike: 0, walk: 0, transit: 0 },
            Travel { from_user_id: STAFFS.flor.id, to_user_id: SERVICE_USERS.joy.id, car: 83, bike: 0, walk: 0, transit: 0 },
            Travel { from_user_id: STAFFS.flor.id, to_user_id: SERVICE_USERS.kay.id, car: 78, bike: 0, walk: 0, transit: 0 },
            Travel { from_user_id: STAFFS.flor.id, to_user_id: SERVICE_USERS.mana.id, car: 76, bike: 0, walk: 0, transit: 0 },
            Travel { from_user_id: STAFFS.flor.id, to_user_id: SERVICE_USERS.ray.id, car: 73, bike: 0, walk: 0, transit: 0 },
            Travel { from_user_id: STAFFS.flor.id, to_user_id: SERVICE_USERS.rhia.id, car: 80, bike: 0, walk: 0, transit: 0 },
            Travel { from_user_id: STAFFS.flor.id, to_user_id: SERVICE_USERS.sara.id, car: 75, bike: 0, walk: 0, transit: 0 },
            Travel { from_user_id: STAFFS.flor.id, to_user_id: SERVICE_USERS.wade.id, car: 79, bike: 0, walk: 0, transit: 0 },
            Travel { from_user_id: STAFFS.flor.id, to_user_id: SERVICE_USERS.evel.id, car: 77, bike: 0, walk: 0, transit: 0 },
            Travel { from_user_id: STAFFS.flor.id, to_user_id: SERVICE_USERS.kevi.id, car: 78, bike: 0, walk: 0, transit: 0 },
            Travel { from_user_id: STAFFS.flor.id, to_user_id: SERVICE_USERS.rama.id, car: 75, bike: 0, walk: 0, transit: 0 },
        ],
        gab: &[
            Travel { from_user_id: STAFFS.gab.id, to_user_id: SERVICE_USERS.chan.id, car: 12, bike: 46, walk: 0, transit: 82 },
            Travel { from_user_id: STAFFS.gab.id, to_user_id: SERVICE_USERS.gat.id, car: 10, bike: 38, walk: 0, transit: 62 },
            Travel { from_user_id: STAFFS.gab.id, to_user_id: SERVICE_USERS.gal.id, car: 7, bike: 23, walk: 75, transit: 35 },
            Travel { from_user_id: STAFFS.gab.id, to_user_id: SERVICE_USERS.jed.id, car: 1, bike: 2, walk: 6, transit: 0 },
            Travel { from_user_id: STAFFS.gab.id, to_user_id: SERVICE_USERS.jota.id, car: 1, bike: 2, walk: 6, transit: 0 },
            Travel { from_user_id: STAFFS.gab.id, to_user_id: SERVICE_USERS.jen.id, car: 7, bike: 27, walk: 85, transit: 37 },
            Travel { from_user_id: STAFFS.gab.id, to_user_id: SERVICE_USERS.julliet.id, car: 12, bike: 44, walk: 0, transit: 69 },
            Travel { from_user_id: STAFFS.gab.id, to_user_id: SERVICE_USERS.joy.id, car: 9, bike: 24, walk: 78, transit: 68 },
            Travel { from_user_id: STAFFS.gab.id, to_user_id: SERVICE_USERS.kay.id, car: 4, bike: 13, walk: 40, transit: 26 },
            Travel { from_user_id: STAFFS.gab.id, to_user_id: SERVICE_USERS.mana.id, car: 3, bike: 15, walk: 50, transit: 21 },
            Travel { from_user_id: STAFFS.gab.id, to_user_id: SERVICE_USERS.ray.id, car: 6, bike: 31, walk: 77, transit: 32 },
            Travel { from_user_id: STAFFS.gab.id, to_user_id: SERVICE_USERS.rhia.id, car: 20, bike: 83, walk: 0, transit: 85 },
            Travel { from_user_id: STAFFS.gab.id, to_user_id: SERVICE_USERS.sara.id, car: 7, bike: 23, walk: 74, transit: 33 },
            Travel { from_user_id: STAFFS.gab.id, to_user_id: SERVICE_USERS.wade.id, car: 15, bike: 52, walk: 0, transit: 77 },
            Travel { from_user_id: STAFFS.gab.id, to_user_id: SERVICE_USERS.evel.id, car: 2, bike: 8, walk: 23, transit: 13 },
            Travel { from_user_id: STAFFS.gab.id, to_user_id: SERVICE_USERS.kevi.id, car: 12, bike: 43, walk: 0, transit: 65 },
            Travel { from_user_id: STAFFS.gab.id, to_user_id: SERVICE_USERS.rama.id, car: 15, bike: 55, walk: 0, transit: 79 },
        ],
        tina: &[
            Travel { from_user_id: STAFFS.tina.id, to_user_id: SERVICE_USERS.chan.id, car: 12, bike: 43, walk: 0, transit: 82 },
            Travel { from_user_id: STAFFS.tina.id, to_user_id: SERVICE_USERS.gat.id, car: 10, bike: 35, walk: 0, transit: 61 },
            Travel { from_user_id: STAFFS.tina.id, to_user_id: SERVICE_USERS.gal.id, car: 8, bike: 29, walk: 0, transit: 41 },
            Travel { from_user_id: STAFFS.tina.id, to_user_id: SERVICE_USERS.jed.id, car: 3, bike: 10, walk: 24, transit: 29 },
            Travel { from_user_id: STAFFS.tina.id, to_user_id: SERVICE_USERS.jota.id, car: 4, bike: 10, walk: 25, transit: 27 },
            Travel { from_user_id: STAFFS.tina.id, to_user_id: SERVICE_USERS.jen.id, car: 7, bike: 24, walk: 76, transit: 37 },
            Travel { from_user_id: STAFFS.tina.id, to_user_id: SERVICE_USERS.julliet.id, car: 11, bike: 41, walk: 0, transit: 66 },
            Travel { from_user_id: STAFFS.tina.id, to_user_id: SERVICE_USERS.joy.id, car: 10, bike: 29, walk: 85, transit: 71 },
            Travel { from_user_id: STAFFS.tina.id, to_user_id: SERVICE_USERS.kay.id, car: 4, bike: 10, walk: 30, transit: 27 },
            Travel { from_user_id: STAFFS.tina.id, to_user_id: SERVICE_USERS.mana.id, car: 3, bike: 12, walk: 37, transit: 22 },
            Travel { from_user_id: STAFFS.tina.id, to_user_id: SERVICE_USERS.ray.id, car: 7, bike: 36, walk: 0, transit: 38 },
            Travel { from_user_id: STAFFS.tina.id, to_user_id: SERVICE_USERS.rhia.id, car: 19, bike: 88, walk: 0, transit: 82 },
            Travel { from_user_id: STAFFS.tina.id, to_user_id: SERVICE_USERS.sara.id, car: 9, bike: 29, walk: 0, transit: 39 },
            Travel { from_user_id: STAFFS.tina.id, to_user_id: SERVICE_USERS.wade.id, car: 15, bike: 48, walk: 0, transit: 75 },
            Travel { from_user_id: STAFFS.tina.id, to_user_id: SERVICE_USERS.evel.id, car: 4, bike: 13, walk: 31, transit: 36 },
            Travel { from_user_id: STAFFS.tina.id, to_user_id: SERVICE_USERS.kevi.id, car: 12, bike: 40, walk: 0, transit: 63 },
            Travel { from_user_id: STAFFS.tina.id, to_user_id: SERVICE_USERS.rama.id, car: 15, bike: 52, walk: 0, transit: 81 },
        ],
        lins: &[
            Travel { from_user_id: STAFFS.lins.id, to_user_id: SERVICE_USERS.chan.id, car: 25, bike: 0, walk: 0, transit: 80 },
            Travel { from_user_id: STAFFS.lins.id, to_user_id: SERVICE_USERS.gat.id, car: 23, bike: 86, walk: 0, transit: 64 },
            Travel { from_user_id: STAFFS.lins.id, to_user_id: SERVICE_USERS.gal.id, car: 28, bike: 0, walk: 0, transit: 79 },
            Travel { from_user_id: STAFFS.lins.id, to_user_id: SERVICE_USERS.jed.id, car: 23, bike: 81, walk: 0, transit: 69 },
            Travel { from_user_id: STAFFS.lins.id, to_user_id: SERVICE_USERS.jota.id, car: 23, bike: 81, walk: 0, transit: 69 },
            Travel { from_user_id: STAFFS.lins.id, to_user_id: SERVICE_USERS.jen.id, car: 27, bike: 78, walk: 0, transit: 64 },
            Travel { from_user_id: STAFFS.lins.id, to_user_id: SERVICE_USERS.julliet.id, car: 23, bike: 88, walk: 0, transit: 67 },
            Travel { from_user_id: STAFFS.lins.id, to_user_id: SERVICE_USERS.joy.id, car: 30, bike: 0, walk: 0, transit: 83 },
            Travel { from_user_id: STAFFS.lins.id, to_user_id: SERVICE_USERS.kay.id, car: 23, bike: 76, walk: 0, transit: 62 },
            Travel { from_user_id: STAFFS.lins.id, to_user_id: SERVICE_USERS.mana.id, car: 22, bike: 76, walk: 0, transit: 57 },
            Travel { from_user_id: STAFFS.lins.id, to_user_id: SERVICE_USERS.ray.id, car: 27, bike: 0, walk: 0, transit: 77 },
            Travel { from_user_id: STAFFS.lins.id, to_user_id: SERVICE_USERS.rhia.id, car: 25, bike: 0, walk: 0, transit: 90 },
            Travel { from_user_id: STAFFS.lins.id, to_user_id: SERVICE_USERS.sara.id, car: 28, bike: 0, walk: 0, transit: 78 },
            Travel { from_user_id: STAFFS.lins.id, to_user_id: SERVICE_USERS.wade.id, car: 25, bike: 0, walk: 0, transit: 74 },
            Travel { from_user_id: STAFFS.lins.id, to_user_id: SERVICE_USERS.evel.id, car: 23, bike: 81, walk: 0, transit: 75 },
            Travel { from_user_id: STAFFS.lins.id, to_user_id: SERVICE_USERS.kevi.id, car: 24, bike: 75, walk: 0, transit: 60 },
            Travel { from_user_id: STAFFS.lins.id, to_user_id: SERVICE_USERS.rama.id, car: 21, bike: 0, walk: 0, transit: 77 },
        ],
        lisa: &[
            Travel { from_user_id: STAFFS.lisa.id, to_user_id: SERVICE_USERS.chan.id, car: 13, bike: 49, walk: 0, transit: 84 },
            Travel { from_user_id: STAFFS.lisa.id, to_user_id: SERVICE_USERS.gat.id, car: 11, bike: 41, walk: 0, transit: 64 },
            Travel { from_user_id: STAFFS.lisa.id, to_user_id: SERVICE_USERS.gal.id, car: 5, bike: 17, walk: 56, transit: 29 },
            Travel { from_user_id: STAFFS.lisa.id, to_user_id: SERVICE_USERS.jed.id, car: 2, bike: 6, walk: 19, transit: 17 },
            Travel { from_user_id: STAFFS.lisa.id, to_user_id: SERVICE_USERS.jota.id, car: 2, bike: 5, walk: 17, transit: 15 },
            Travel { from_user_id: STAFFS.lisa.id, to_user_id: SERVICE_USERS.jen.id, car: 8, bike: 30, walk: 0, transit: 38 },
            Travel { from_user_id: STAFFS.lisa.id, to_user_id: SERVICE_USERS.julliet.id, car: 13, bike: 47, walk: 0, transit: 70 },
            Travel { from_user_id: STAFFS.lisa.id, to_user_id: SERVICE_USERS.joy.id, car: 9, bike: 27, walk: 87, transit: 64 },
            Travel { from_user_id: STAFFS.lisa.id, to_user_id: SERVICE_USERS.kay.id, car: 5, bike: 18, walk: 55, transit: 28 },
            Travel { from_user_id: STAFFS.lisa.id, to_user_id: SERVICE_USERS.mana.id, car: 4, bike: 20, walk: 65, transit: 22 },
            Travel { from_user_id: STAFFS.lisa.id, to_user_id: SERVICE_USERS.ray.id, car: 4, bike: 25, walk: 59, transit: 26 },
            Travel { from_user_id: STAFFS.lisa.id, to_user_id: SERVICE_USERS.rhia.id, car: 21, bike: 86, walk: 0, transit: 83 },
            Travel { from_user_id: STAFFS.lisa.id, to_user_id: SERVICE_USERS.sara.id, car: 5, bike: 17, walk: 55, transit: 27 },
            Travel { from_user_id: STAFFS.lisa.id, to_user_id: SERVICE_USERS.wade.id, car: 16, bike: 54, walk: 0, transit: 79 },
            Travel { from_user_id: STAFFS.lisa.id, to_user_id: SERVICE_USERS.evel.id, car: 2, bike: 10, walk: 32, transit: 28 },
            Travel { from_user_id: STAFFS.lisa.id, to_user_id: SERVICE_USERS.kevi.id, car: 13, bike: 46, walk: 0, transit: 66 },
            Travel { from_user_id: STAFFS.lisa.id, to_user_id: SERVICE_USERS.rama.id, car: 17, bike: 58, walk: 0, transit: 75 },
        ],
        sura: &[
            Travel { from_user_id: STAFFS.sura.id, to_user_id: SERVICE_USERS.chan.id, car: 15, bike: 63, walk: 0, transit: 71 },
            Travel { from_user_id: STAFFS.sura.id, to_user_id: SERVICE_USERS.gat.id, car: 18, bike: 69, walk: 0, transit: 72 },
            Travel { from_user_id: STAFFS.sura.id, to_user_id: SERVICE_USERS.gal.id, car: 19, bike: 0, walk: 0, transit: 84 },
            Travel { from_user_id: STAFFS.sura.id, to_user_id: SERVICE_USERS.jed.id, car: 19, bike: 0, walk: 0, transit: 85 },
            Travel { from_user_id: STAFFS.sura.id, to_user_id: SERVICE_USERS.jota.id, car: 19, bike: 0, walk: 0, transit: 86 },
            Travel { from_user_id: STAFFS.sura.id, to_user_id: SERVICE_USERS.jen.id, car: 18, bike: 78, walk: 0, transit: 82 },
            Travel { from_user_id: STAFFS.sura.id, to_user_id: SERVICE_USERS.julliet.id, car: 16, bike: 61, walk: 0, transit: 65 },
            Travel { from_user_id: STAFFS.sura.id, to_user_id: SERVICE_USERS.joy.id, car: 20, bike: 78, walk: 0, transit: 86 },
            Travel { from_user_id: STAFFS.sura.id, to_user_id: SERVICE_USERS.kay.id, car: 18, bike: 0, walk: 0, transit: 90 },
            Travel { from_user_id: STAFFS.sura.id, to_user_id: SERVICE_USERS.mana.id, car: 17, bike: 0, walk: 0, transit: 87 },
            Travel { from_user_id: STAFFS.sura.id, to_user_id: SERVICE_USERS.ray.id, car: 18, bike: 0, walk: 0, transit: 76 },
            Travel { from_user_id: STAFFS.sura.id, to_user_id: SERVICE_USERS.rhia.id, car: 7, bike: 17, walk: 56, transit: 33 },
            Travel { from_user_id: STAFFS.sura.id, to_user_id: SERVICE_USERS.sara.id, car: 19, bike: 0, walk: 0, transit: 83 },
            Travel { from_user_id: STAFFS.sura.id, to_user_id: SERVICE_USERS.wade.id, car: 13, bike: 54, walk: 0, transit: 64 },
            Travel { from_user_id: STAFFS.sura.id, to_user_id: SERVICE_USERS.evel.id, car: 19, bike: 87, walk: 0, transit: 0 },
            Travel { from_user_id: STAFFS.sura.id, to_user_id: SERVICE_USERS.kevi.id, car: 22, bike: 82, walk: 0, transit: 78 },
            Travel { from_user_id: STAFFS.sura.id, to_user_id: SERVICE_USERS.rama.id, car: 17, bike: 56, walk: 0, transit: 77 },
        ],
        vict: &[
            Travel { from_user_id: STAFFS.vict.id, to_user_id: SERVICE_USERS.chan.id, car: 10, bike: 16, walk: 39, transit: 33 },
            Travel { from_user_id: STAFFS.vict.id, to_user_id: SERVICE_USERS.gat.id, car: 13, bike: 28, walk: 0, transit: 27 },
            Travel { from_user_id: STAFFS.vict.id, to_user_id: SERVICE_USERS.gal.id, car: 19, bike: 57, walk: 0, transit: 76 },
            Travel { from_user_id: STAFFS.vict.id, to_user_id: SERVICE_USERS.jed.id, car: 18, bike: 54, walk: 0, transit: 77 },
            Travel { from_user_id: STAFFS.vict.id, to_user_id: SERVICE_USERS.jota.id, car: 18, bike: 54, walk: 0, transit: 78 },
            Travel { from_user_id: STAFFS.vict.id, to_user_id: SERVICE_USERS.jen.id, car: 16, bike: 37, walk: 0, transit: 53 },
            Travel { from_user_id: STAFFS.vict.id, to_user_id: SERVICE_USERS.julliet.id, car: 11, bike: 20, walk: 67, transit: 21 },
            Travel { from_user_id: STAFFS.vict.id, to_user_id: SERVICE_USERS.joy.id, car: 17, bike: 37, walk: 0, transit: 74 },
            Travel { from_user_id: STAFFS.vict.id, to_user_id: SERVICE_USERS.kay.id, car: 18, bike: 58, walk: 0, transit: 73 },
            Travel { from_user_id: STAFFS.vict.id, to_user_id: SERVICE_USERS.mana.id, car: 17, bike: 60, walk: 0, transit: 69 },
            Travel { from_user_id: STAFFS.vict.id, to_user_id: SERVICE_USERS.ray.id, car: 17, bike: 61, walk: 0, transit: 69 },
            Travel { from_user_id: STAFFS.vict.id, to_user_id: SERVICE_USERS.rhia.id, car: 15, bike: 33, walk: 0, transit: 40 },
            Travel { from_user_id: STAFFS.vict.id, to_user_id: SERVICE_USERS.sara.id, car: 19, bike: 58, walk: 0, transit: 75 },
            Travel { from_user_id: STAFFS.vict.id, to_user_id: SERVICE_USERS.wade.id, car: 8, bike: 13, walk: 42, transit: 23 },
            Travel { from_user_id: STAFFS.vict.id, to_user_id: SERVICE_USERS.evel.id, car: 18, bike: 46, walk: 0, transit: 84 },
            Travel { from_user_id: STAFFS.vict.id, to_user_id: SERVICE_USERS.kevi.id, car: 17, bike: 38, walk: 0, transit: 36 },
            Travel { from_user_id: STAFFS.vict.id, to_user_id: SERVICE_USERS.rama.id, car: 12, bike: 24, walk: 76, transit: 46 },
        ],
        manj: &[
            Travel { from_user_id: STAFFS.manj.id, to_user_id: SERVICE_USERS.chan.id, car: 25, bike: 0, walk: 0, transit: 0 },
            Travel { from_user_id: STAFFS.manj.id, to_user_id: SERVICE_USERS.gat.id, car: 26, bike: 0, walk: 0, transit: 0 },
            Travel { from_user_id: STAFFS.manj.id, to_user_id: SERVICE_USERS.gal.id, car: 16, bike: 70, walk: 0, transit: 78 },
            Travel { from_user_id: STAFFS.manj.id, to_user_id: SERVICE_USERS.jed.id, car: 18, bike: 76, walk: 0, transit: 80 },
            Travel { from_user_id: STAFFS.manj.id, to_user_id: SERVICE_USERS.jota.id, car: 18, bike: 76, walk: 0, transit: 80 },
            Travel { from_user_id: STAFFS.manj.id, to_user_id: SERVICE_USERS.jen.id, car: 24, bike: 0, walk: 0, transit: 85 },
            Travel { from_user_id: STAFFS.manj.id, to_user_id: SERVICE_USERS.julliet.id, car: 26, bike: 0, walk: 0, transit: 0 },
            Travel { from_user_id: STAFFS.manj.id, to_user_id: SERVICE_USERS.joy.id, car: 24, bike: 0, walk: 0, transit: 89 },
            Travel { from_user_id: STAFFS.manj.id, to_user_id: SERVICE_USERS.kay.id, car: 19, bike: 72, walk: 0, transit: 70 },
            Travel { from_user_id: STAFFS.manj.id, to_user_id: SERVICE_USERS.mana.id, car: 19, bike: 73, walk: 0, transit: 69 },
            Travel { from_user_id: STAFFS.manj.id, to_user_id: SERVICE_USERS.ray.id, car: 15, bike: 75, walk: 0, transit: 70 },
            Travel { from_user_id: STAFFS.manj.id, to_user_id: SERVICE_USERS.rhia.id, car: 28, bike: 0, walk: 0, transit: 0 },
            Travel { from_user_id: STAFFS.manj.id, to_user_id: SERVICE_USERS.sara.id, car: 16, bike: 70, walk: 0, transit: 76 },
            Travel { from_user_id: STAFFS.manj.id, to_user_id: SERVICE_USERS.wade.id, car: 24, bike: 0, walk: 0, transit: 0 },
            Travel { from_user_id: STAFFS.manj.id, to_user_id: SERVICE_USERS.evel.id, car: 18, bike: 80, walk: 0, transit: 83 },
            Travel { from_user_id: STAFFS.manj.id, to_user_id: SERVICE_USERS.kevi.id, car: 29, bike: 0, walk: 0, transit: 0 },
            Travel { from_user_id: STAFFS.manj.id, to_user_id: SERVICE_USERS.rama.id, car: 27, bike: 0, walk: 0, transit: 0 },
        ],
        chan: &[
            Travel { from_user_id: SERVICE_USERS.chan.id, to_user_id: SERVICE_USERS.gat.id, car: 7, bike: 18, walk: 58, transit: 32 },
            Travel { from_user_id: SERVICE_USERS.chan.id, to_user_id: SERVICE_USERS.gal.id, car: 17, bike: 66, walk: 0, transit: 85 },
            Travel { from_user_id: SERVICE_USERS.chan.id, to_user_id: SERVICE_USERS.jed.id, car: 13, bike: 48, walk: 0, transit: 81 },
            Travel { from_user_id: SERVICE_USERS.chan.id, to_user_id: SERVICE_USERS.jota.id, car: 13, bike: 48, walk: 0, transit: 81 },
            Travel { from_user_id: SERVICE_USERS.chan.id, to_user_id: SERVICE_USERS.jen.id, car: 9, bike: 25, walk: 81, transit: 57 },
            Travel { from_user_id: SERVICE_USERS.chan.id, to_user_id: SERVICE_USERS.julliet.id, car: 5, bike: 12, walk: 39, transit: 27 },
            Travel { from_user_id: SERVICE_USERS.chan.id, to_user_id: SERVICE_USERS.joy.id, car: 13, bike: 43, walk: 0, transit: 80 },
            Travel { from_user_id: SERVICE_USERS.chan.id, to_user_id: SERVICE_USERS.kay.id, car: 13, bike: 46, walk: 0, transit: 75 },
            Travel { from_user_id: SERVICE_USERS.chan.id, to_user_id: SERVICE_USERS.mana.id, car: 13, bike: 48, walk: 0, transit: 71 },
            Travel { from_user_id: SERVICE_USERS.chan.id, to_user_id: SERVICE_USERS.ray.id, car: 16, bike: 73, walk: 0, transit: 82 },
            Travel { from_user_id: SERVICE_USERS.chan.id, to_user_id: SERVICE_USERS.rhia.id, car: 16, bike: 50, walk: 0, transit: 58 },
            Travel { from_user_id: SERVICE_USERS.chan.id, to_user_id: SERVICE_USERS.sara.id, car: 18, bike: 66, walk: 0, transit: 84 },
            Travel { from_user_id: SERVICE_USERS.chan.id, to_user_id: SERVICE_USERS.wade.id, car: 5, bike: 11, walk: 30, transit: 30 },
            Travel { from_user_id: SERVICE_USERS.chan.id, to_user_id: SERVICE_USERS.evel.id, car: 11, bike: 40, walk: 0, transit: 85 },
            Travel { from_user_id: SERVICE_USERS.chan.id, to_user_id: SERVICE_USERS.kevi.id, car: 9, bike: 26, walk: 87, transit: 40 },
            Travel { from_user_id: SERVICE_USERS.chan.id, to_user_id: SERVICE_USERS.rama.id, car: 6, bike: 18, walk: 57, transit: 44 },
        ],
        gat: &[
            Travel { from_user_id: SERVICE_USERS.gat.id, to_user_id: SERVICE_USERS.chan.id, car: 7, bike: 18, walk: 58, transit: 35 },
            Travel { from_user_id: SERVICE_USERS.gat.id, to_user_id: SERVICE_USERS.gal.id, car: 15, bike: 57, walk: 0, transit: 78 },
            Travel { from_user_id: SERVICE_USERS.gat.id, to_user_id: SERVICE_USERS.jed.id, car: 10, bike: 39, walk: 0, transit: 66 },
            Travel { from_user_id: SERVICE_USERS.gat.id, to_user_id: SERVICE_USERS.jota.id, car: 10, bike: 40, walk: 0, transit: 66 },
            Travel { from_user_id: SERVICE_USERS.gat.id, to_user_id: SERVICE_USERS.jen.id, car: 6, bike: 16, walk: 53, transit: 41 },
            Travel { from_user_id: SERVICE_USERS.gat.id, to_user_id: SERVICE_USERS.julliet.id, car: 3, bike: 10, walk: 32, transit: 18 },
            Travel { from_user_id: SERVICE_USERS.gat.id, to_user_id: SERVICE_USERS.joy.id, car: 11, bike: 34, walk: 0, transit: 67 },
            Travel { from_user_id: SERVICE_USERS.gat.id, to_user_id: SERVICE_USERS.kay.id, car: 11, bike: 37, walk: 0, transit: 61 },
            Travel { from_user_id: SERVICE_USERS.gat.id, to_user_id: SERVICE_USERS.mana.id, car: 10, bike: 39, walk: 0, transit: 57 },
            Travel { from_user_id: SERVICE_USERS.gat.id, to_user_id: SERVICE_USERS.ray.id, car: 14, bike: 65, walk: 0, transit: 73 },
            Travel { from_user_id: SERVICE_USERS.gat.id, to_user_id: SERVICE_USERS.rhia.id, car: 19, bike: 56, walk: 0, transit: 59 },
            Travel { from_user_id: SERVICE_USERS.gat.id, to_user_id: SERVICE_USERS.sara.id, car: 15, bike: 57, walk: 0, transit: 76 },
            Travel { from_user_id: SERVICE_USERS.gat.id, to_user_id: SERVICE_USERS.wade.id, car: 8, bike: 19, walk: 62, transit: 27 },
            Travel { from_user_id: SERVICE_USERS.gat.id, to_user_id: SERVICE_USERS.evel.id, car: 9, bike: 31, walk: 0, transit: 73 },
            Travel { from_user_id: SERVICE_USERS.gat.id, to_user_id: SERVICE_USERS.kevi.id, car: 6, bike: 16, walk: 51, transit: 28 },
            Travel { from_user_id: SERVICE_USERS.gat.id, to_user_id: SERVICE_USERS.rama.id, car: 7, bike: 20, walk: 65, transit: 50 },
        ],
        gal: &[
            Travel { from_user_id: SERVICE_USERS.gal.id, to_user_id: SERVICE_USERS.chan.id, car: 17, bike: 66, walk: 0, transit: 88 },
            Travel { from_user_id: SERVICE_USERS.gal.id, to_user_id: SERVICE_USERS.gat.id, car: 15, bike: 58, walk: 0, transit: 77 },
            Travel { from_user_id: SERVICE_USERS.gal.id, to_user_id: SERVICE_USERS.jed.id, car: 7, bike: 23, walk: 72, transit: 34 },
            Travel { from_user_id: SERVICE_USERS.gal.id, to_user_id: SERVICE_USERS.jota.id, car: 7, bike: 22, walk: 71, transit: 35 },
            Travel { from_user_id: SERVICE_USERS.gal.id, to_user_id: SERVICE_USERS.jen.id, car: 13, bike: 47, walk: 0, transit: 53 },
            Travel { from_user_id: SERVICE_USERS.gal.id, to_user_id: SERVICE_USERS.julliet.id, car: 17, bike: 64, walk: 0, transit: 80 },
            Travel { from_user_id: SERVICE_USERS.gal.id, to_user_id: SERVICE_USERS.joy.id, car: 13, bike: 44, walk: 0, transit: 70 },
            Travel { from_user_id: SERVICE_USERS.gal.id, to_user_id: SERVICE_USERS.kay.id, car: 9, bike: 34, walk: 0, transit: 47 },
            Travel { from_user_id: SERVICE_USERS.gal.id, to_user_id: SERVICE_USERS.mana.id, car: 9, bike: 36, walk: 0, transit: 42 },
            Travel { from_user_id: SERVICE_USERS.gal.id, to_user_id: SERVICE_USERS.ray.id, car: 2, bike: 14, walk: 23, transit: 0 },
            Travel { from_user_id: SERVICE_USERS.gal.id, to_user_id: SERVICE_USERS.rhia.id, car: 20, bike: 88, walk: 0, transit: 84 },
            Travel { from_user_id: SERVICE_USERS.gal.id, to_user_id: SERVICE_USERS.sara.id, car: 2, bike: 3, walk: 9, transit: 0 },
            Travel { from_user_id: SERVICE_USERS.gal.id, to_user_id: SERVICE_USERS.wade.id, car: 16, bike: 67, walk: 0, transit: 85 },
            Travel { from_user_id: SERVICE_USERS.gal.id, to_user_id: SERVICE_USERS.evel.id, car: 7, bike: 27, walk: 85, transit: 45 },
            Travel { from_user_id: SERVICE_USERS.gal.id, to_user_id: SERVICE_USERS.kevi.id, car: 18, bike: 63, walk: 0, transit: 77 },
            Travel { from_user_id: SERVICE_USERS.gal.id, to_user_id: SERVICE_USERS.rama.id, car: 19, bike: 75, walk: 0, transit: 81 },
        ],
        jed: &[
            Travel { from_user_id: SERVICE_USERS.jed.id, to_user_id: SERVICE_USERS.chan.id, car: 12, bike: 47, walk: 0, transit: 84 },
            Travel { from_user_id: SERVICE_USERS.jed.id, to_user_id: SERVICE_USERS.gat.id, car: 10, bike: 39, walk: 0, transit: 64 },
            Travel { from_user_id: SERVICE_USERS.jed.id, to_user_id: SERVICE_USERS.gal.id, car: 7, bike: 22, walk: 72, transit: 36 },
            Travel { from_user_id: SERVICE_USERS.jed.id, to_user_id: SERVICE_USERS.jota.id, car: 0, bike: 1, walk: 2, transit: 0 },
            Travel { from_user_id: SERVICE_USERS.jed.id, to_user_id: SERVICE_USERS.jen.id, car: 7, bike: 28, walk: 87, transit: 39 },
            Travel { from_user_id: SERVICE_USERS.jed.id, to_user_id: SERVICE_USERS.julliet.id, car: 12, bike: 45, walk: 0, transit: 71 },
            Travel { from_user_id: SERVICE_USERS.jed.id, to_user_id: SERVICE_USERS.joy.id, car: 9, bike: 24, walk: 80, transit: 69 },
            Travel { from_user_id: SERVICE_USERS.jed.id, to_user_id: SERVICE_USERS.kay.id, car: 4, bike: 14, walk: 42, transit: 29 },
            Travel { from_user_id: SERVICE_USERS.jed.id, to_user_id: SERVICE_USERS.mana.id, car: 3, bike: 16, walk: 52, transit: 23 },
            Travel { from_user_id: SERVICE_USERS.jed.id, to_user_id: SERVICE_USERS.ray.id, car: 6, bike: 30, walk: 75, transit: 33 },
            Travel { from_user_id: SERVICE_USERS.jed.id, to_user_id: SERVICE_USERS.rhia.id, car: 20, bike: 84, walk: 0, transit: 84 },
            Travel { from_user_id: SERVICE_USERS.jed.id, to_user_id: SERVICE_USERS.sara.id, car: 7, bike: 22, walk: 71, transit: 34 },
            Travel { from_user_id: SERVICE_USERS.jed.id, to_user_id: SERVICE_USERS.wade.id, car: 15, bike: 52, walk: 0, transit: 79 },
            Travel { from_user_id: SERVICE_USERS.jed.id, to_user_id: SERVICE_USERS.evel.id, car: 2, bike: 8, walk: 25, transit: 16 },
            Travel { from_user_id: SERVICE_USERS.jed.id, to_user_id: SERVICE_USERS.kevi.id, car: 12, bike: 44, walk: 0, transit: 67 },
            Travel { from_user_id: SERVICE_USERS.jed.id, to_user_id: SERVICE_USERS.rama.id, car: 15, bike: 56, walk: 0, transit: 74 },
        ],
        jota: &[
            Travel { from_user_id: SERVICE_USERS.jota.id, to_user_id: SERVICE_USERS.chan.id, car: 12, bike: 47, walk: 0, transit: 85 },
            Travel { from_user_id: SERVICE_USERS.jota.id, to_user_id: SERVICE_USERS.gat.id, car: 10, bike: 39, walk: 0, transit: 65 },
            Travel { from_user_id: SERVICE_USERS.jota.id, to_user_id: SERVICE_USERS.gal.id, car: 7, bike: 22, walk: 71, transit: 36 },
            Travel { from_user_id: SERVICE_USERS.jota.id, to_user_id: SERVICE_USERS.jed.id, car: 0, bike: 1, walk: 2, transit: 0 },
            Travel { from_user_id: SERVICE_USERS.jota.id, to_user_id: SERVICE_USERS.jen.id, car: 7, bike: 28, walk: 88, transit: 40 },
            Travel { from_user_id: SERVICE_USERS.jota.id, to_user_id: SERVICE_USERS.julliet.id, car: 12, bike: 45, walk: 0, transit: 72 },
            Travel { from_user_id: SERVICE_USERS.jota.id, to_user_id: SERVICE_USERS.joy.id, car: 9, bike: 25, walk: 81, transit: 69 },
            Travel { from_user_id: SERVICE_USERS.jota.id, to_user_id: SERVICE_USERS.kay.id, car: 4, bike: 14, walk: 42, transit: 30 },
            Travel { from_user_id: SERVICE_USERS.jota.id, to_user_id: SERVICE_USERS.mana.id, car: 3, bike: 16, walk: 52, transit: 24 },
            Travel { from_user_id: SERVICE_USERS.jota.id, to_user_id: SERVICE_USERS.ray.id, car: 6, bike: 30, walk: 73, transit: 32 },
            Travel { from_user_id: SERVICE_USERS.jota.id, to_user_id: SERVICE_USERS.rhia.id, car: 20, bike: 84, walk: 0, transit: 85 },
            Travel { from_user_id: SERVICE_USERS.jota.id, to_user_id: SERVICE_USERS.sara.id, car: 7, bike: 22, walk: 70, transit: 34 },
            Travel { from_user_id: SERVICE_USERS.jota.id, to_user_id: SERVICE_USERS.wade.id, car: 15, bike: 52, walk: 0, transit: 80 },
            Travel { from_user_id: SERVICE_USERS.jota.id, to_user_id: SERVICE_USERS.evel.id, car: 3, bike: 8, walk: 26, transit: 16 },
            Travel { from_user_id: SERVICE_USERS.jota.id, to_user_id: SERVICE_USERS.kevi.id, car: 12, bike: 44, walk: 0, transit: 68 },
            Travel { from_user_id: SERVICE_USERS.jota.id, to_user_id: SERVICE_USERS.rama.id, car: 16, bike: 56, walk: 0, transit: 75 },
        ],
        jen: &[
            Travel { from_user_id: SERVICE_USERS.jen.id, to_user_id: SERVICE_USERS.chan.id, car: 9, bike: 25, walk: 81, transit: 62 },
            Travel { from_user_id: SERVICE_USERS.jen.id, to_user_id: SERVICE_USERS.gat.id, car: 6, bike: 16, walk: 53, transit: 40 },
            Travel { from_user_id: SERVICE_USERS.jen.id, to_user_id: SERVICE_USERS.gal.id, car: 12, bike: 46, walk: 0, transit: 55 },
            Travel { from_user_id: SERVICE_USERS.jen.id, to_user_id: SERVICE_USERS.jed.id, car: 7, bike: 29, walk: 87, transit: 42 },
            Travel { from_user_id: SERVICE_USERS.jen.id, to_user_id: SERVICE_USERS.jota.id, car: 7, bike: 29, walk: 88, transit: 42 },
            Travel { from_user_id: SERVICE_USERS.jen.id, to_user_id: SERVICE_USERS.julliet.id, car: 8, bike: 23, walk: 75, transit: 44 },
            Travel { from_user_id: SERVICE_USERS.jen.id, to_user_id: SERVICE_USERS.joy.id, car: 8, bike: 21, walk: 70, transit: 45 },
            Travel { from_user_id: SERVICE_USERS.jen.id, to_user_id: SERVICE_USERS.kay.id, car: 8, bike: 27, walk: 85, transit: 37 },
            Travel { from_user_id: SERVICE_USERS.jen.id, to_user_id: SERVICE_USERS.mana.id, car: 7, bike: 29, walk: 85, transit: 33 },
            Travel { from_user_id: SERVICE_USERS.jen.id, to_user_id: SERVICE_USERS.ray.id, car: 11, bike: 54, walk: 0, transit: 50 },
            Travel { from_user_id: SERVICE_USERS.jen.id, to_user_id: SERVICE_USERS.rhia.id, car: 20, bike: 68, walk: 0, transit: 79 },
            Travel { from_user_id: SERVICE_USERS.jen.id, to_user_id: SERVICE_USERS.sara.id, car: 12, bike: 46, walk: 0, transit: 54 },
            Travel { from_user_id: SERVICE_USERS.jen.id, to_user_id: SERVICE_USERS.wade.id, car: 11, bike: 30, walk: 0, transit: 55 },
            Travel { from_user_id: SERVICE_USERS.jen.id, to_user_id: SERVICE_USERS.evel.id, car: 6, bike: 21, walk: 65, transit: 48 },
            Travel { from_user_id: SERVICE_USERS.jen.id, to_user_id: SERVICE_USERS.kevi.id, car: 9, bike: 22, walk: 71, transit: 41 },
            Travel { from_user_id: SERVICE_USERS.jen.id, to_user_id: SERVICE_USERS.rama.id, car: 12, bike: 34, walk: 0, transit: 66 },
        ],
        julliet: &[
            Travel { from_user_id: SERVICE_USERS.julliet.id, to_user_id: SERVICE_USERS.chan.id, car: 5, bike: 12, walk: 39, transit: 30 },
            Travel { from_user_id: SERVICE_USERS.julliet.id, to_user_id: SERVICE_USERS.gat.id, car: 3, bike: 10, walk: 32, transit: 17 },
            Travel { from_user_id: SERVICE_USERS.julliet.id, to_user_id: SERVICE_USERS.gal.id, car: 17, bike: 64, walk: 0, transit: 78 },
            Travel { from_user_id: SERVICE_USERS.julliet.id, to_user_id: SERVICE_USERS.jed.id, car: 12, bike: 46, walk: 0, transit: 67 },
            Travel { from_user_id: SERVICE_USERS.julliet.id, to_user_id: SERVICE_USERS.jota.id, car: 12, bike: 46, walk: 0, transit: 67 },
            Travel { from_user_id: SERVICE_USERS.julliet.id, to_user_id: SERVICE_USERS.jen.id, car: 8, bike: 23, walk: 75, transit: 41 },
            Travel { from_user_id: SERVICE_USERS.julliet.id, to_user_id: SERVICE_USERS.joy.id, car: 13, bike: 41, walk: 0, transit: 69 },
            Travel { from_user_id: SERVICE_USERS.julliet.id, to_user_id: SERVICE_USERS.kay.id, car: 13, bike: 44, walk: 0, transit: 60 },
            Travel { from_user_id: SERVICE_USERS.julliet.id, to_user_id: SERVICE_USERS.mana.id, car: 12, bike: 46, walk: 0, transit: 57 },
            Travel { from_user_id: SERVICE_USERS.julliet.id, to_user_id: SERVICE_USERS.ray.id, car: 16, bike: 71, walk: 0, transit: 73 },
            Travel { from_user_id: SERVICE_USERS.julliet.id, to_user_id: SERVICE_USERS.rhia.id, car: 16, bike: 48, walk: 0, transit: 52 },
            Travel { from_user_id: SERVICE_USERS.julliet.id, to_user_id: SERVICE_USERS.sara.id, car: 17, bike: 63, walk: 0, transit: 77 },
            Travel { from_user_id: SERVICE_USERS.julliet.id, to_user_id: SERVICE_USERS.wade.id, car: 5, bike: 11, walk: 35, transit: 22 },
            Travel { from_user_id: SERVICE_USERS.julliet.id, to_user_id: SERVICE_USERS.evel.id, car: 10, bike: 38, walk: 0, transit: 71 },
            Travel { from_user_id: SERVICE_USERS.julliet.id, to_user_id: SERVICE_USERS.kevi.id, car: 8, bike: 22, walk: 73, transit: 23 },
            Travel { from_user_id: SERVICE_USERS.julliet.id, to_user_id: SERVICE_USERS.rama.id, car: 4, bike: 11, walk: 36, transit: 41 },
        ],
        joy: &[
            Travel { from_user_id: SERVICE_USERS.joy.id, to_user_id: SERVICE_USERS.chan.id, car: 14, bike: 43, walk: 0, transit: 83 },
            Travel { from_user_id: SERVICE_USERS.joy.id, to_user_id: SERVICE_USERS.gat.id, car: 12, bike: 34, walk: 0, transit: 66 },
            Travel { from_user_id: SERVICE_USERS.joy.id, to_user_id: SERVICE_USERS.gal.id, car: 13, bike: 43, walk: 0, transit: 66 },
            Travel { from_user_id: SERVICE_USERS.joy.id, to_user_id: SERVICE_USERS.jed.id, car: 8, bike: 25, walk: 80, transit: 72 },
            Travel { from_user_id: SERVICE_USERS.joy.id, to_user_id: SERVICE_USERS.jota.id, car: 8, bike: 26, walk: 81, transit: 73 },
            Travel { from_user_id: SERVICE_USERS.joy.id, to_user_id: SERVICE_USERS.jen.id, car: 9, bike: 21, walk: 70, transit: 45 },
            Travel { from_user_id: SERVICE_USERS.joy.id, to_user_id: SERVICE_USERS.julliet.id, car: 14, bike: 41, walk: 0, transit: 71 },
            Travel { from_user_id: SERVICE_USERS.joy.id, to_user_id: SERVICE_USERS.kay.id, car: 11, bike: 33, walk: 0, transit: 72 },
            Travel { from_user_id: SERVICE_USERS.joy.id, to_user_id: SERVICE_USERS.mana.id, car: 10, bike: 35, walk: 0, transit: 69 },
            Travel { from_user_id: SERVICE_USERS.joy.id, to_user_id: SERVICE_USERS.ray.id, car: 12, bike: 51, walk: 0, transit: 58 },
            Travel { from_user_id: SERVICE_USERS.joy.id, to_user_id: SERVICE_USERS.rhia.id, car: 22, bike: 68, walk: 0, transit: 72 },
            Travel { from_user_id: SERVICE_USERS.joy.id, to_user_id: SERVICE_USERS.sara.id, car: 13, bike: 43, walk: 0, transit: 65 },
            Travel { from_user_id: SERVICE_USERS.joy.id, to_user_id: SERVICE_USERS.wade.id, car: 15, bike: 47, walk: 0, transit: 81 },
            Travel { from_user_id: SERVICE_USERS.joy.id, to_user_id: SERVICE_USERS.evel.id, car: 7, bike: 17, walk: 57, transit: 77 },
            Travel { from_user_id: SERVICE_USERS.joy.id, to_user_id: SERVICE_USERS.kevi.id, car: 14, bike: 40, walk: 0, transit: 67 },
            Travel { from_user_id: SERVICE_USERS.joy.id, to_user_id: SERVICE_USERS.rama.id, car: 17, bike: 51, walk: 0, transit: 84 },
        ],
        kay: &[
            Travel { from_user_id: SERVICE_USERS.kay.id, to_user_id: SERVICE_USERS.chan.id, car: 13, bike: 46, walk: 0, transit: 81 },
            Travel { from_user_id: SERVICE_USERS.kay.id, to_user_id: SERVICE_USERS.gat.id, car: 11, bike: 37, walk: 0, transit: 60 },
            Travel { from_user_id: SERVICE_USERS.kay.id, to_user_id: SERVICE_USERS.gal.id, car: 10, bike: 33, walk: 0, transit: 50 },
            Travel { from_user_id: SERVICE_USERS.kay.id, to_user_id: SERVICE_USERS.jed.id, car: 5, bike: 14, walk: 42, transit: 33 },
            Travel { from_user_id: SERVICE_USERS.kay.id, to_user_id: SERVICE_USERS.jota.id, car: 5, bike: 14, walk: 42, transit: 34 },
            Travel { from_user_id: SERVICE_USERS.kay.id, to_user_id: SERVICE_USERS.jen.id, car: 8, bike: 27, walk: 85, transit: 35 },
            Travel { from_user_id: SERVICE_USERS.kay.id, to_user_id: SERVICE_USERS.julliet.id, car: 13, bike: 44, walk: 0, transit: 65 },
            Travel { from_user_id: SERVICE_USERS.kay.id, to_user_id: SERVICE_USERS.joy.id, car: 12, bike: 33, walk: 0, transit: 72 },
            Travel { from_user_id: SERVICE_USERS.kay.id, to_user_id: SERVICE_USERS.mana.id, car: 1, bike: 4, walk: 12, transit: 11 },
            Travel { from_user_id: SERVICE_USERS.kay.id, to_user_id: SERVICE_USERS.ray.id, car: 9, bike: 41, walk: 0, transit: 47 },
            Travel { from_user_id: SERVICE_USERS.kay.id, to_user_id: SERVICE_USERS.rhia.id, car: 20, bike: 0, walk: 0, transit: 80 },
            Travel { from_user_id: SERVICE_USERS.kay.id, to_user_id: SERVICE_USERS.sara.id, car: 10, bike: 33, walk: 0, transit: 48 },
            Travel { from_user_id: SERVICE_USERS.kay.id, to_user_id: SERVICE_USERS.wade.id, car: 15, bike: 51, walk: 0, transit: 75 },
            Travel { from_user_id: SERVICE_USERS.kay.id, to_user_id: SERVICE_USERS.evel.id, car: 5, bike: 17, walk: 51, transit: 39 },
            Travel { from_user_id: SERVICE_USERS.kay.id, to_user_id: SERVICE_USERS.kevi.id, car: 13, bike: 43, walk: 0, transit: 62 },
            Travel { from_user_id: SERVICE_USERS.kay.id, to_user_id: SERVICE_USERS.rama.id, car: 17, bike: 55, walk: 0, transit: 81 },
        ],
        mana: &[
            Travel { from_user_id: SERVICE_USERS.mana.id, to_user_id: SERVICE_USERS.chan.id, car: 13, bike: 48, walk: 0, transit: 79 },
            Travel { from_user_id: SERVICE_USERS.mana.id, to_user_id: SERVICE_USERS.gat.id, car: 11, bike: 39, walk: 0, transit: 56 },
            Travel { from_user_id: SERVICE_USERS.mana.id, to_user_id: SERVICE_USERS.gal.id, car: 9, bike: 35, walk: 0, transit: 47 },
            Travel { from_user_id: SERVICE_USERS.mana.id, to_user_id: SERVICE_USERS.jed.id, car: 4, bike: 16, walk: 52, transit: 30 },
            Travel { from_user_id: SERVICE_USERS.mana.id, to_user_id: SERVICE_USERS.jota.id, car: 4, bike: 16, walk: 52, transit: 31 },
            Travel { from_user_id: SERVICE_USERS.mana.id, to_user_id: SERVICE_USERS.jen.id, car: 8, bike: 29, walk: 85, transit: 32 },
            Travel { from_user_id: SERVICE_USERS.mana.id, to_user_id: SERVICE_USERS.julliet.id, car: 13, bike: 46, walk: 0, transit: 61 },
            Travel { from_user_id: SERVICE_USERS.mana.id, to_user_id: SERVICE_USERS.joy.id, car: 11, bike: 35, walk: 0, transit: 69 },
            Travel { from_user_id: SERVICE_USERS.mana.id, to_user_id: SERVICE_USERS.kay.id, car: 1, bike: 4, walk: 12, transit: 11 },
            Travel { from_user_id: SERVICE_USERS.mana.id, to_user_id: SERVICE_USERS.ray.id, car: 8, bike: 43, walk: 0, transit: 44 },
            Travel { from_user_id: SERVICE_USERS.mana.id, to_user_id: SERVICE_USERS.rhia.id, car: 19, bike: 0, walk: 0, transit: 84 },
            Travel { from_user_id: SERVICE_USERS.mana.id, to_user_id: SERVICE_USERS.sara.id, car: 9, bike: 35, walk: 0, transit: 45 },
            Travel { from_user_id: SERVICE_USERS.mana.id, to_user_id: SERVICE_USERS.wade.id, car: 14, bike: 53, walk: 0, transit: 71 },
            Travel { from_user_id: SERVICE_USERS.mana.id, to_user_id: SERVICE_USERS.evel.id, car: 4, bike: 19, walk: 60, transit: 36 },
            Travel { from_user_id: SERVICE_USERS.mana.id, to_user_id: SERVICE_USERS.kevi.id, car: 13, bike: 45, walk: 0, transit: 59 },
            Travel { from_user_id: SERVICE_USERS.mana.id, to_user_id: SERVICE_USERS.rama.id, car: 16, bike: 57, walk: 0, transit: 83 },
        ],
        ray: &[
            Travel { from_user_id: SERVICE_USERS.ray.id, to_user_id: SERVICE_USERS.chan.id, car: 16, bike: 67, walk: 0, transit: 86 },
            Travel { from_user_id: SERVICE_USERS.ray.id, to_user_id: SERVICE_USERS.gat.id, car: 15, bike: 58, walk: 0, transit: 72 },
            Travel { from_user_id: SERVICE_USERS.ray.id, to_user_id: SERVICE_USERS.gal.id, car: 1, bike: 7, walk: 23, transit: 0 },
            Travel { from_user_id: SERVICE_USERS.ray.id, to_user_id: SERVICE_USERS.jed.id, car: 6, bike: 23, walk: 75, transit: 29 },
            Travel { from_user_id: SERVICE_USERS.ray.id, to_user_id: SERVICE_USERS.jota.id, car: 7, bike: 23, walk: 73, transit: 30 },
            Travel { from_user_id: SERVICE_USERS.ray.id, to_user_id: SERVICE_USERS.jen.id, car: 12, bike: 48, walk: 0, transit: 49 },
            Travel { from_user_id: SERVICE_USERS.ray.id, to_user_id: SERVICE_USERS.julliet.id, car: 17, bike: 65, walk: 0, transit: 78 },
            Travel { from_user_id: SERVICE_USERS.ray.id, to_user_id: SERVICE_USERS.joy.id, car: 13, bike: 44, walk: 0, transit: 65 },
            Travel { from_user_id: SERVICE_USERS.ray.id, to_user_id: SERVICE_USERS.kay.id, car: 9, bike: 34, walk: 0, transit: 42 },
            Travel { from_user_id: SERVICE_USERS.ray.id, to_user_id: SERVICE_USERS.mana.id, car: 9, bike: 36, walk: 0, transit: 37 },
            Travel { from_user_id: SERVICE_USERS.ray.id, to_user_id: SERVICE_USERS.rhia.id, car: 19, bike: 90, walk: 0, transit: 81 },
            Travel { from_user_id: SERVICE_USERS.ray.id, to_user_id: SERVICE_USERS.sara.id, car: 1, bike: 7, walk: 21, transit: 0 },
            Travel { from_user_id: SERVICE_USERS.ray.id, to_user_id: SERVICE_USERS.wade.id, car: 14, bike: 69, walk: 0, transit: 82 },
            Travel { from_user_id: SERVICE_USERS.ray.id, to_user_id: SERVICE_USERS.evel.id, car: 7, bike: 27, walk: 88, transit: 41 },
            Travel { from_user_id: SERVICE_USERS.ray.id, to_user_id: SERVICE_USERS.kevi.id, car: 18, bike: 64, walk: 0, transit: 74 },
            Travel { from_user_id: SERVICE_USERS.ray.id, to_user_id: SERVICE_USERS.rama.id, car: 18, bike: 76, walk: 0, transit: 79 },
        ],
        rhia: &[
            Travel { from_user_id: SERVICE_USERS.rhia.id, to_user_id: SERVICE_USERS.chan.id, car: 16, bike: 49, walk: 0, transit: 59 },
            Travel { from_user_id: SERVICE_USERS.rhia.id, to_user_id: SERVICE_USERS.gat.id, car: 18, bike: 56, walk: 0, transit: 60 },
            Travel { from_user_id: SERVICE_USERS.rhia.id, to_user_id: SERVICE_USERS.gal.id, car: 21, bike: 88, walk: 0, transit: 86 },
            Travel { from_user_id: SERVICE_USERS.rhia.id, to_user_id: SERVICE_USERS.jed.id, car: 21, bike: 85, walk: 0, transit: 89 },
            Travel { from_user_id: SERVICE_USERS.rhia.id, to_user_id: SERVICE_USERS.jota.id, car: 21, bike: 85, walk: 0, transit: 89 },
            Travel { from_user_id: SERVICE_USERS.rhia.id, to_user_id: SERVICE_USERS.jen.id, car: 20, bike: 68, walk: 0, transit: 73 },
            Travel { from_user_id: SERVICE_USERS.rhia.id, to_user_id: SERVICE_USERS.julliet.id, car: 16, bike: 48, walk: 0, transit: 52 },
            Travel { from_user_id: SERVICE_USERS.rhia.id, to_user_id: SERVICE_USERS.joy.id, car: 22, bike: 68, walk: 0, transit: 83 },
            Travel { from_user_id: SERVICE_USERS.rhia.id, to_user_id: SERVICE_USERS.kay.id, car: 20, bike: 0, walk: 0, transit: 87 },
            Travel { from_user_id: SERVICE_USERS.rhia.id, to_user_id: SERVICE_USERS.mana.id, car: 19, bike: 0, walk: 0, transit: 84 },
            Travel { from_user_id: SERVICE_USERS.rhia.id, to_user_id: SERVICE_USERS.ray.id, car: 20, bike: 0, walk: 0, transit: 81 },
            Travel { from_user_id: SERVICE_USERS.rhia.id, to_user_id: SERVICE_USERS.sara.id, car: 21, bike: 89, walk: 0, transit: 85 },
            Travel { from_user_id: SERVICE_USERS.rhia.id, to_user_id: SERVICE_USERS.wade.id, car: 14, bike: 40, walk: 0, transit: 51 },
            Travel { from_user_id: SERVICE_USERS.rhia.id, to_user_id: SERVICE_USERS.evel.id, car: 21, bike: 77, walk: 0, transit: 0 },
            Travel { from_user_id: SERVICE_USERS.rhia.id, to_user_id: SERVICE_USERS.kevi.id, car: 21, bike: 69, walk: 0, transit: 68 },
            Travel { from_user_id: SERVICE_USERS.rhia.id, to_user_id: SERVICE_USERS.rama.id, car: 15, bike: 43, walk: 0, transit: 64 },
        ],
        sara: &[
            Travel { from_user_id: SERVICE_USERS.sara.id, to_user_id: SERVICE_USERS.chan.id, car: 17, bike: 66, walk: 0, transit: 88 },
            Travel { from_user_id: SERVICE_USERS.sara.id, to_user_id: SERVICE_USERS.gat.id, car: 16, bike: 58, walk: 0, transit: 75 },
            Travel { from_user_id: SERVICE_USERS.sara.id, to_user_id: SERVICE_USERS.gal.id, car: 2, bike: 3, walk: 9, transit: 0 },
            Travel { from_user_id: SERVICE_USERS.sara.id, to_user_id: SERVICE_USERS.jed.id, car: 7, bike: 23, walk: 71, transit: 33 },
            Travel { from_user_id: SERVICE_USERS.sara.id, to_user_id: SERVICE_USERS.jota.id, car: 7, bike: 22, walk: 70, transit: 33 },
            Travel { from_user_id: SERVICE_USERS.sara.id, to_user_id: SERVICE_USERS.jen.id, car: 13, bike: 47, walk: 0, transit: 52 },
            Travel { from_user_id: SERVICE_USERS.sara.id, to_user_id: SERVICE_USERS.julliet.id, car: 17, bike: 64, walk: 0, transit: 79 },
            Travel { from_user_id: SERVICE_USERS.sara.id, to_user_id: SERVICE_USERS.joy.id, car: 14, bike: 44, walk: 0, transit: 69 },
            Travel { from_user_id: SERVICE_USERS.sara.id, to_user_id: SERVICE_USERS.kay.id, car: 10, bike: 33, walk: 0, transit: 46 },
            Travel { from_user_id: SERVICE_USERS.sara.id, to_user_id: SERVICE_USERS.mana.id, car: 9, bike: 35, walk: 0, transit: 40 },
            Travel { from_user_id: SERVICE_USERS.sara.id, to_user_id: SERVICE_USERS.ray.id, car: 2, bike: 14, walk: 21, transit: 0 },
            Travel { from_user_id: SERVICE_USERS.sara.id, to_user_id: SERVICE_USERS.rhia.id, car: 19, bike: 89, walk: 0, transit: 83 },
            Travel { from_user_id: SERVICE_USERS.sara.id, to_user_id: SERVICE_USERS.wade.id, car: 15, bike: 68, walk: 0, transit: 84 },
            Travel { from_user_id: SERVICE_USERS.sara.id, to_user_id: SERVICE_USERS.evel.id, car: 7, bike: 27, walk: 84, transit: 44 },
            Travel { from_user_id: SERVICE_USERS.sara.id, to_user_id: SERVICE_USERS.kevi.id, car: 18, bike: 63, walk: 0, transit: 76 },
            Travel { from_user_id: SERVICE_USERS.sara.id, to_user_id: SERVICE_USERS.rama.id, car: 19, bike: 75, walk: 0, transit: 80 },
        ],
        wade: &[
            Travel { from_user_id: SERVICE_USERS.wade.id, to_user_id: SERVICE_USERS.chan.id, car: 5, bike: 11, walk: 30, transit: 35 },
            Travel { from_user_id: SERVICE_USERS.wade.id, to_user_id: SERVICE_USERS.gat.id, car: 8, bike: 19, walk: 62, transit: 28 },
            Travel { from_user_id: SERVICE_USERS.wade.id, to_user_id: SERVICE_USERS.gal.id, car: 17, bike: 68, walk: 0, transit: 85 },
            Travel { from_user_id: SERVICE_USERS.wade.id, to_user_id: SERVICE_USERS.jed.id, car: 15, bike: 53, walk: 0, transit: 77 },
            Travel { from_user_id: SERVICE_USERS.wade.id, to_user_id: SERVICE_USERS.jota.id, car: 15, bike: 54, walk: 0, transit: 77 },
            Travel { from_user_id: SERVICE_USERS.wade.id, to_user_id: SERVICE_USERS.jen.id, car: 11, bike: 30, walk: 0, transit: 52 },
            Travel { from_user_id: SERVICE_USERS.wade.id, to_user_id: SERVICE_USERS.julliet.id, car: 5, bike: 11, walk: 35, transit: 25 },
            Travel { from_user_id: SERVICE_USERS.wade.id, to_user_id: SERVICE_USERS.joy.id, car: 15, bike: 48, walk: 0, transit: 76 },
            Travel { from_user_id: SERVICE_USERS.wade.id, to_user_id: SERVICE_USERS.kay.id, car: 16, bike: 51, walk: 0, transit: 70 },
            Travel { from_user_id: SERVICE_USERS.wade.id, to_user_id: SERVICE_USERS.mana.id, car: 15, bike: 54, walk: 0, transit: 66 },
            Travel { from_user_id: SERVICE_USERS.wade.id, to_user_id: SERVICE_USERS.ray.id, car: 15, bike: 71, walk: 0, transit: 79 },
            Travel { from_user_id: SERVICE_USERS.wade.id, to_user_id: SERVICE_USERS.rhia.id, car: 14, bike: 41, walk: 0, transit: 43 },
            Travel { from_user_id: SERVICE_USERS.wade.id, to_user_id: SERVICE_USERS.sara.id, car: 17, bike: 69, walk: 0, transit: 84 },
            Travel { from_user_id: SERVICE_USERS.wade.id, to_user_id: SERVICE_USERS.evel.id, car: 14, bike: 45, walk: 0, transit: 81 },
            Travel { from_user_id: SERVICE_USERS.wade.id, to_user_id: SERVICE_USERS.kevi.id, car: 12, bike: 31, walk: 0, transit: 36 },
            Travel { from_user_id: SERVICE_USERS.wade.id, to_user_id: SERVICE_USERS.rama.id, car: 5, bike: 14, walk: 41, transit: 34 },
        ],
        evel: &[
            Travel { from_user_id: SERVICE_USERS.evel.id, to_user_id: SERVICE_USERS.chan.id, car: 12, bike: 40, walk: 0, transit: 86 },
            Travel { from_user_id: SERVICE_USERS.evel.id, to_user_id: SERVICE_USERS.gat.id, car: 9, bike: 32, walk: 0, transit: 71 },
            Travel { from_user_id: SERVICE_USERS.evel.id, to_user_id: SERVICE_USERS.gal.id, car: 7, bike: 26, walk: 85, transit: 47 },
            Travel { from_user_id: SERVICE_USERS.evel.id, to_user_id: SERVICE_USERS.jed.id, car: 2, bike: 9, walk: 25, transit: 17 },
            Travel { from_user_id: SERVICE_USERS.evel.id, to_user_id: SERVICE_USERS.jota.id, car: 2, bike: 9, walk: 26, transit: 18 },
            Travel { from_user_id: SERVICE_USERS.evel.id, to_user_id: SERVICE_USERS.jen.id, car: 6, bike: 21, walk: 65, transit: 47 },
            Travel { from_user_id: SERVICE_USERS.evel.id, to_user_id: SERVICE_USERS.julliet.id, car: 11, bike: 38, walk: 0, transit: 76 },
            Travel { from_user_id: SERVICE_USERS.evel.id, to_user_id: SERVICE_USERS.joy.id, car: 7, bike: 18, walk: 57, transit: 70 },
            Travel { from_user_id: SERVICE_USERS.evel.id, to_user_id: SERVICE_USERS.kay.id, car: 5, bike: 16, walk: 51, transit: 38 },
            Travel { from_user_id: SERVICE_USERS.evel.id, to_user_id: SERVICE_USERS.mana.id, car: 4, bike: 18, walk: 60, transit: 32 },
            Travel { from_user_id: SERVICE_USERS.evel.id, to_user_id: SERVICE_USERS.ray.id, car: 6, bike: 34, walk: 88, transit: 44 },
            Travel { from_user_id: SERVICE_USERS.evel.id, to_user_id: SERVICE_USERS.rhia.id, car: 21, bike: 77, walk: 0, transit: 86 },
            Travel { from_user_id: SERVICE_USERS.evel.id, to_user_id: SERVICE_USERS.sara.id, car: 7, bike: 26, walk: 84, transit: 45 },
            Travel { from_user_id: SERVICE_USERS.evel.id, to_user_id: SERVICE_USERS.wade.id, car: 14, bike: 45, walk: 0, transit: 83 },
            Travel { from_user_id: SERVICE_USERS.evel.id, to_user_id: SERVICE_USERS.kevi.id, car: 12, bike: 37, walk: 0, transit: 74 },
            Travel { from_user_id: SERVICE_USERS.evel.id, to_user_id: SERVICE_USERS.rama.id, car: 15, bike: 49, walk: 0, transit: 80 },
        ],
        kevi: &[
            Travel { from_user_id: SERVICE_USERS.kevi.id, to_user_id: SERVICE_USERS.chan.id, car: 9, bike: 26, walk: 87, transit: 44 },
            Travel { from_user_id: SERVICE_USERS.kevi.id, to_user_id: SERVICE_USERS.gat.id, car: 6, bike: 16, walk: 51, transit: 26 },
            Travel { from_user_id: SERVICE_USERS.kevi.id, to_user_id: SERVICE_USERS.gal.id, car: 17, bike: 62, walk: 0, transit: 80 },
            Travel { from_user_id: SERVICE_USERS.kevi.id, to_user_id: SERVICE_USERS.jed.id, car: 12, bike: 45, walk: 0, transit: 69 },
            Travel { from_user_id: SERVICE_USERS.kevi.id, to_user_id: SERVICE_USERS.jota.id, car: 13, bike: 45, walk: 0, transit: 69 },
            Travel { from_user_id: SERVICE_USERS.kevi.id, to_user_id: SERVICE_USERS.jen.id, car: 9, bike: 22, walk: 71, transit: 44 },
            Travel { from_user_id: SERVICE_USERS.kevi.id, to_user_id: SERVICE_USERS.julliet.id, car: 8, bike: 22, walk: 73, transit: 25 },
            Travel { from_user_id: SERVICE_USERS.kevi.id, to_user_id: SERVICE_USERS.joy.id, car: 13, bike: 40, walk: 0, transit: 70 },
            Travel { from_user_id: SERVICE_USERS.kevi.id, to_user_id: SERVICE_USERS.kay.id, car: 13, bike: 43, walk: 0, transit: 64 },
            Travel { from_user_id: SERVICE_USERS.kevi.id, to_user_id: SERVICE_USERS.mana.id, car: 12, bike: 45, walk: 0, transit: 60 },
            Travel { from_user_id: SERVICE_USERS.kevi.id, to_user_id: SERVICE_USERS.ray.id, car: 16, bike: 70, walk: 0, transit: 75 },
            Travel { from_user_id: SERVICE_USERS.kevi.id, to_user_id: SERVICE_USERS.rhia.id, car: 22, bike: 69, walk: 0, transit: 68 },
            Travel { from_user_id: SERVICE_USERS.kevi.id, to_user_id: SERVICE_USERS.sara.id, car: 17, bike: 62, walk: 0, transit: 79 },
            Travel { from_user_id: SERVICE_USERS.kevi.id, to_user_id: SERVICE_USERS.wade.id, car: 12, bike: 31, walk: 0, transit: 36 },
            Travel { from_user_id: SERVICE_USERS.kevi.id, to_user_id: SERVICE_USERS.evel.id, car: 11, bike: 37, walk: 0, transit: 75 },
            Travel { from_user_id: SERVICE_USERS.kevi.id, to_user_id: SERVICE_USERS.rama.id, car: 9, bike: 29, walk: 0, transit: 57 },
        ],
        rama: &[
            Travel { from_user_id: SERVICE_USERS.rama.id, to_user_id: SERVICE_USERS.chan.id, car: 6, bike: 18, walk: 57, transit: 47 },
            Travel { from_user_id: SERVICE_USERS.rama.id, to_user_id: SERVICE_USERS.gat.id, car: 7, bike: 20, walk: 65, transit: 51 },
            Travel { from_user_id: SERVICE_USERS.rama.id, to_user_id: SERVICE_USERS.gal.id, car: 20, bike: 74, walk: 0, transit: 84 },
            Travel { from_user_id: SERVICE_USERS.rama.id, to_user_id: SERVICE_USERS.jed.id, car: 15, bike: 57, walk: 0, transit: 75 },
            Travel { from_user_id: SERVICE_USERS.rama.id, to_user_id: SERVICE_USERS.jota.id, car: 16, bike: 57, walk: 0, transit: 75 },
            Travel { from_user_id: SERVICE_USERS.rama.id, to_user_id: SERVICE_USERS.jen.id, car: 12, bike: 34, walk: 0, transit: 52 },
            Travel { from_user_id: SERVICE_USERS.rama.id, to_user_id: SERVICE_USERS.julliet.id, car: 4, bike: 11, walk: 36, transit: 46 },
            Travel { from_user_id: SERVICE_USERS.rama.id, to_user_id: SERVICE_USERS.joy.id, car: 16, bike: 51, walk: 0, transit: 75 },
            Travel { from_user_id: SERVICE_USERS.rama.id, to_user_id: SERVICE_USERS.kay.id, car: 16, bike: 55, walk: 0, transit: 70 },
            Travel { from_user_id: SERVICE_USERS.rama.id, to_user_id: SERVICE_USERS.mana.id, car: 15, bike: 57, walk: 0, transit: 66 },
            Travel { from_user_id: SERVICE_USERS.rama.id, to_user_id: SERVICE_USERS.ray.id, car: 19, bike: 82, walk: 0, transit: 78 },
            Travel { from_user_id: SERVICE_USERS.rama.id, to_user_id: SERVICE_USERS.rhia.id, car: 16, bike: 43, walk: 0, transit: 63 },
            Travel { from_user_id: SERVICE_USERS.rama.id, to_user_id: SERVICE_USERS.sara.id, car: 20, bike: 74, walk: 0, transit: 83 },
            Travel { from_user_id: SERVICE_USERS.rama.id, to_user_id: SERVICE_USERS.wade.id, car: 5, bike: 14, walk: 41, transit: 36 },
            Travel { from_user_id: SERVICE_USERS.rama.id, to_user_id: SERVICE_USERS.evel.id, car: 14, bike: 49, walk: 0, transit: 78 },
            Travel { from_user_id: SERVICE_USERS.rama.id, to_user_id: SERVICE_USERS.kevi.id, car: 9, bike: 28, walk: 0, transit: 58 },
        ],
        /// her journeys in both directions, the ones to her too: no other list holds them
        molly: &[
            Travel { from_user_id: SERVICE_USERS.molly.id, to_user_id: SERVICE_USERS.chan.id, car: 17, bike: 67, walk: 0, transit: 88 },
            Travel { from_user_id: SERVICE_USERS.molly.id, to_user_id: SERVICE_USERS.gat.id, car: 16, bike: 58, walk: 0, transit: 77 },
            Travel { from_user_id: SERVICE_USERS.molly.id, to_user_id: SERVICE_USERS.gal.id, car: 2, bike: 3, walk: 10, transit: 0 },
            Travel { from_user_id: SERVICE_USERS.molly.id, to_user_id: SERVICE_USERS.jed.id, car: 7, bike: 23, walk: 73, transit: 35 },
            Travel { from_user_id: SERVICE_USERS.molly.id, to_user_id: SERVICE_USERS.jota.id, car: 7, bike: 23, walk: 71, transit: 35 },
            Travel { from_user_id: SERVICE_USERS.molly.id, to_user_id: SERVICE_USERS.jen.id, car: 13, bike: 47, walk: 0, transit: 53 },
            Travel { from_user_id: SERVICE_USERS.molly.id, to_user_id: SERVICE_USERS.julliet.id, car: 18, bike: 65, walk: 0, transit: 80 },
            Travel { from_user_id: SERVICE_USERS.molly.id, to_user_id: SERVICE_USERS.joy.id, car: 14, bike: 44, walk: 0, transit: 70 },
            Travel { from_user_id: SERVICE_USERS.molly.id, to_user_id: SERVICE_USERS.kay.id, car: 10, bike: 34, walk: 0, transit: 48 },
            Travel { from_user_id: SERVICE_USERS.molly.id, to_user_id: SERVICE_USERS.mana.id, car: 9, bike: 36, walk: 0, transit: 42 },
            Travel { from_user_id: SERVICE_USERS.molly.id, to_user_id: SERVICE_USERS.ray.id, car: 3, bike: 14, walk: 23, transit: 0 },
            Travel { from_user_id: SERVICE_USERS.molly.id, to_user_id: SERVICE_USERS.rhia.id, car: 20, bike: 89, walk: 0, transit: 84 },
            Travel { from_user_id: SERVICE_USERS.molly.id, to_user_id: SERVICE_USERS.sara.id, car: 0, bike: 1, walk: 2, transit: 0 },
            Travel { from_user_id: SERVICE_USERS.molly.id, to_user_id: SERVICE_USERS.wade.id, car: 15, bike: 68, walk: 0, transit: 85 },
            Travel { from_user_id: SERVICE_USERS.molly.id, to_user_id: SERVICE_USERS.evel.id, car: 7, bike: 27, walk: 86, transit: 46 },
            Travel { from_user_id: SERVICE_USERS.molly.id, to_user_id: SERVICE_USERS.kevi.id, car: 18, bike: 63, walk: 0, transit: 77 },
            Travel { from_user_id: SERVICE_USERS.molly.id, to_user_id: SERVICE_USERS.rama.id, car: 19, bike: 75, walk: 0, transit: 81 },
            Travel { from_user_id: STAFFS.ambi.id, to_user_id: SERVICE_USERS.molly.id, car: 14, bike: 60, walk: 0, transit: 70 },
            Travel { from_user_id: STAFFS.ari.id, to_user_id: SERVICE_USERS.molly.id, car: 9, bike: 29, walk: 0, transit: 41 },
            Travel { from_user_id: STAFFS.bat.id, to_user_id: SERVICE_USERS.molly.id, car: 9, bike: 37, walk: 0, transit: 43 },
            Travel { from_user_id: STAFFS.dewa.id, to_user_id: SERVICE_USERS.molly.id, car: 16, bike: 64, walk: 0, transit: 72 },
            Travel { from_user_id: STAFFS.dian.id, to_user_id: SERVICE_USERS.molly.id, car: 21, bike: 72, walk: 0, transit: 82 },
            Travel { from_user_id: STAFFS.lyn.id, to_user_id: SERVICE_USERS.molly.id, car: 8, bike: 32, walk: 0, transit: 44 },
            Travel { from_user_id: STAFFS.emma.id, to_user_id: SERVICE_USERS.molly.id, car: 10, bike: 44, walk: 0, transit: 58 },
            Travel { from_user_id: STAFFS.freya.id, to_user_id: SERVICE_USERS.molly.id, car: 15, bike: 56, walk: 0, transit: 60 },
            Travel { from_user_id: STAFFS.flor.id, to_user_id: SERVICE_USERS.molly.id, car: 75, bike: 0, walk: 0, transit: 0 },
            Travel { from_user_id: STAFFS.gab.id, to_user_id: SERVICE_USERS.molly.id, car: 7, bike: 23, walk: 75, transit: 35 },
            Travel { from_user_id: STAFFS.tina.id, to_user_id: SERVICE_USERS.molly.id, car: 9, bike: 29, walk: 0, transit: 41 },
            Travel { from_user_id: STAFFS.lins.id, to_user_id: SERVICE_USERS.molly.id, car: 29, bike: 0, walk: 0, transit: 79 },
            Travel { from_user_id: STAFFS.lisa.id, to_user_id: SERVICE_USERS.molly.id, car: 5, bike: 18, walk: 57, transit: 29 },
            Travel { from_user_id: STAFFS.sura.id, to_user_id: SERVICE_USERS.molly.id, car: 19, bike: 0, walk: 0, transit: 84 },
            Travel { from_user_id: STAFFS.vict.id, to_user_id: SERVICE_USERS.molly.id, car: 19, bike: 59, walk: 0, transit: 77 },
            Travel { from_user_id: STAFFS.manj.id, to_user_id: SERVICE_USERS.molly.id, car: 16, bike: 71, walk: 0, transit: 78 },
            Travel { from_user_id: SERVICE_USERS.chan.id, to_user_id: SERVICE_USERS.molly.id, car: 18, bike: 66, walk: 0, transit: 86 },
            Travel { from_user_id: SERVICE_USERS.gat.id, to_user_id: SERVICE_USERS.molly.id, car: 15, bike: 57, walk: 0, transit: 78 },
            Travel { from_user_id: SERVICE_USERS.gal.id, to_user_id: SERVICE_USERS.molly.id, car: 2, bike: 3, walk: 10, transit: 0 },
            Travel { from_user_id: SERVICE_USERS.jed.id, to_user_id: SERVICE_USERS.molly.id, car: 7, bike: 22, walk: 73, transit: 36 },
            Travel { from_user_id: SERVICE_USERS.jota.id, to_user_id: SERVICE_USERS.molly.id, car: 7, bike: 22, walk: 71, transit: 36 },
            Travel { from_user_id: SERVICE_USERS.jen.id, to_user_id: SERVICE_USERS.molly.id, car: 13, bike: 46, walk: 0, transit: 55 },
            Travel { from_user_id: SERVICE_USERS.julliet.id, to_user_id: SERVICE_USERS.molly.id, car: 17, bike: 64, walk: 0, transit: 79 },
            Travel { from_user_id: SERVICE_USERS.joy.id, to_user_id: SERVICE_USERS.molly.id, car: 14, bike: 43, walk: 0, transit: 67 },
            Travel { from_user_id: SERVICE_USERS.kay.id, to_user_id: SERVICE_USERS.molly.id, car: 10, bike: 33, walk: 0, transit: 50 },
            Travel { from_user_id: SERVICE_USERS.mana.id, to_user_id: SERVICE_USERS.molly.id, car: 9, bike: 35, walk: 0, transit: 47 },
            Travel { from_user_id: SERVICE_USERS.ray.id, to_user_id: SERVICE_USERS.molly.id, car: 2, bike: 7, walk: 23, transit: 0 },
            Travel { from_user_id: SERVICE_USERS.rhia.id, to_user_id: SERVICE_USERS.molly.id, car: 21, bike: 90, walk: 0, transit: 86 },
            Travel { from_user_id: SERVICE_USERS.sara.id, to_user_id: SERVICE_USERS.molly.id, car: 0, bike: 1, walk: 2, transit: 0 },
            Travel { from_user_id: SERVICE_USERS.wade.id, to_user_id: SERVICE_USERS.molly.id, car: 17, bike: 69, walk: 0, transit: 85 },
            Travel { from_user_id: SERVICE_USERS.evel.id, to_user_id: SERVICE_USERS.molly.id, car: 7, bike: 26, walk: 86, transit: 47 },
            Travel { from_user_id: SERVICE_USERS.kevi.id, to_user_id: SERVICE_USERS.molly.id, car: 18, bike: 63, walk: 0, transit: 80 },
            Travel { from_user_id: SERVICE_USERS.rama.id, to_user_id: SERVICE_USERS.molly.id, car: 21, bike: 75, walk: 0, transit: 82 },
        ],
        /// her journeys in both directions, the ones to her too: no other list holds them
        mays: &[
            Travel { from_user_id: SERVICE_USERS.mays.id, to_user_id: SERVICE_USERS.chan.id, car: 17, bike: 65, walk: 0, transit: 88 },
            Travel { from_user_id: SERVICE_USERS.mays.id, to_user_id: SERVICE_USERS.gat.id, car: 15, bike: 57, walk: 0, transit: 73 },
            Travel { from_user_id: SERVICE_USERS.mays.id, to_user_id: SERVICE_USERS.gal.id, car: 1, bike: 2, walk: 8, transit: 0 },
            Travel { from_user_id: SERVICE_USERS.mays.id, to_user_id: SERVICE_USERS.jed.id, car: 6, bike: 22, walk: 69, transit: 31 },
            Travel { from_user_id: SERVICE_USERS.mays.id, to_user_id: SERVICE_USERS.jota.id, car: 6, bike: 21, walk: 68, transit: 31 },
            Travel { from_user_id: SERVICE_USERS.mays.id, to_user_id: SERVICE_USERS.jen.id, car: 12, bike: 46, walk: 0, transit: 50 },
            Travel { from_user_id: SERVICE_USERS.mays.id, to_user_id: SERVICE_USERS.julliet.id, car: 17, bike: 63, walk: 0, transit: 77 },
            Travel { from_user_id: SERVICE_USERS.mays.id, to_user_id: SERVICE_USERS.joy.id, car: 13, bike: 43, walk: 0, transit: 67 },
            Travel { from_user_id: SERVICE_USERS.mays.id, to_user_id: SERVICE_USERS.kay.id, car: 9, bike: 33, walk: 0, transit: 43 },
            Travel { from_user_id: SERVICE_USERS.mays.id, to_user_id: SERVICE_USERS.mana.id, car: 8, bike: 35, walk: 0, transit: 38 },
            Travel { from_user_id: SERVICE_USERS.mays.id, to_user_id: SERVICE_USERS.ray.id, car: 2, bike: 13, walk: 19, transit: 0 },
            Travel { from_user_id: SERVICE_USERS.mays.id, to_user_id: SERVICE_USERS.rhia.id, car: 20, bike: 88, walk: 0, transit: 82 },
            Travel { from_user_id: SERVICE_USERS.mays.id, to_user_id: SERVICE_USERS.sara.id, car: 2, bike: 3, walk: 9, transit: 0 },
            Travel { from_user_id: SERVICE_USERS.mays.id, to_user_id: SERVICE_USERS.wade.id, car: 16, bike: 67, walk: 0, transit: 84 },
            Travel { from_user_id: SERVICE_USERS.mays.id, to_user_id: SERVICE_USERS.evel.id, car: 6, bike: 26, walk: 82, transit: 42 },
            Travel { from_user_id: SERVICE_USERS.mays.id, to_user_id: SERVICE_USERS.kevi.id, car: 17, bike: 62, walk: 0, transit: 75 },
            Travel { from_user_id: SERVICE_USERS.mays.id, to_user_id: SERVICE_USERS.rama.id, car: 20, bike: 74, walk: 0, transit: 78 },
            Travel { from_user_id: SERVICE_USERS.mays.id, to_user_id: SERVICE_USERS.molly.id, car: 2, bike: 3, walk: 11, transit: 0 },
            Travel { from_user_id: STAFFS.ambi.id, to_user_id: SERVICE_USERS.mays.id, car: 14, bike: 59, walk: 0, transit: 66 },
            Travel { from_user_id: STAFFS.ari.id, to_user_id: SERVICE_USERS.mays.id, car: 8, bike: 28, walk: 90, transit: 37 },
            Travel { from_user_id: STAFFS.bat.id, to_user_id: SERVICE_USERS.mays.id, car: 8, bike: 35, walk: 0, transit: 38 },
            Travel { from_user_id: STAFFS.dewa.id, to_user_id: SERVICE_USERS.mays.id, car: 16, bike: 63, walk: 0, transit: 69 },
            Travel { from_user_id: STAFFS.dian.id, to_user_id: SERVICE_USERS.mays.id, car: 20, bike: 71, walk: 0, transit: 79 },
            Travel { from_user_id: STAFFS.lyn.id, to_user_id: SERVICE_USERS.mays.id, car: 8, bike: 31, walk: 0, transit: 40 },
            Travel { from_user_id: STAFFS.emma.id, to_user_id: SERVICE_USERS.mays.id, car: 10, bike: 42, walk: 0, transit: 53 },
            Travel { from_user_id: STAFFS.freya.id, to_user_id: SERVICE_USERS.mays.id, car: 14, bike: 55, walk: 0, transit: 57 },
            Travel { from_user_id: STAFFS.flor.id, to_user_id: SERVICE_USERS.mays.id, car: 75, bike: 0, walk: 0, transit: 0 },
            Travel { from_user_id: STAFFS.gab.id, to_user_id: SERVICE_USERS.mays.id, car: 7, bike: 22, walk: 71, transit: 31 },
            Travel { from_user_id: STAFFS.tina.id, to_user_id: SERVICE_USERS.mays.id, car: 8, bike: 28, walk: 90, transit: 37 },
            Travel { from_user_id: STAFFS.lins.id, to_user_id: SERVICE_USERS.mays.id, car: 28, bike: 0, walk: 0, transit: 76 },
            Travel { from_user_id: STAFFS.lisa.id, to_user_id: SERVICE_USERS.mays.id, car: 4, bike: 16, walk: 53, transit: 25 },
            Travel { from_user_id: STAFFS.sura.id, to_user_id: SERVICE_USERS.mays.id, car: 19, bike: 0, walk: 0, transit: 81 },
            Travel { from_user_id: STAFFS.vict.id, to_user_id: SERVICE_USERS.mays.id, car: 19, bike: 57, walk: 0, transit: 75 },
            Travel { from_user_id: STAFFS.manj.id, to_user_id: SERVICE_USERS.mays.id, car: 16, bike: 69, walk: 0, transit: 74 },
            Travel { from_user_id: SERVICE_USERS.chan.id, to_user_id: SERVICE_USERS.mays.id, car: 17, bike: 65, walk: 0, transit: 85 },
            Travel { from_user_id: SERVICE_USERS.gat.id, to_user_id: SERVICE_USERS.mays.id, car: 15, bike: 56, walk: 0, transit: 74 },
            Travel { from_user_id: SERVICE_USERS.gal.id, to_user_id: SERVICE_USERS.mays.id, car: 2, bike: 2, walk: 8, transit: 0 },
            Travel { from_user_id: SERVICE_USERS.jed.id, to_user_id: SERVICE_USERS.mays.id, car: 7, bike: 21, walk: 69, transit: 32 },
            Travel { from_user_id: SERVICE_USERS.jota.id, to_user_id: SERVICE_USERS.mays.id, car: 6, bike: 21, walk: 68, transit: 31 },
            Travel { from_user_id: SERVICE_USERS.jen.id, to_user_id: SERVICE_USERS.mays.id, car: 12, bike: 45, walk: 0, transit: 52 },
            Travel { from_user_id: SERVICE_USERS.julliet.id, to_user_id: SERVICE_USERS.mays.id, car: 16, bike: 63, walk: 0, transit: 75 },
            Travel { from_user_id: SERVICE_USERS.joy.id, to_user_id: SERVICE_USERS.mays.id, car: 13, bike: 42, walk: 0, transit: 63 },
            Travel { from_user_id: SERVICE_USERS.kay.id, to_user_id: SERVICE_USERS.mays.id, car: 9, bike: 32, walk: 0, transit: 46 },
            Travel { from_user_id: SERVICE_USERS.mana.id, to_user_id: SERVICE_USERS.mays.id, car: 9, bike: 34, walk: 0, transit: 43 },
            Travel { from_user_id: SERVICE_USERS.ray.id, to_user_id: SERVICE_USERS.mays.id, car: 2, bike: 6, walk: 19, transit: 0 },
            Travel { from_user_id: SERVICE_USERS.rhia.id, to_user_id: SERVICE_USERS.mays.id, car: 21, bike: 88, walk: 0, transit: 84 },
            Travel { from_user_id: SERVICE_USERS.sara.id, to_user_id: SERVICE_USERS.mays.id, car: 2, bike: 3, walk: 9, transit: 0 },
            Travel { from_user_id: SERVICE_USERS.wade.id, to_user_id: SERVICE_USERS.mays.id, car: 17, bike: 68, walk: 0, transit: 83 },
            Travel { from_user_id: SERVICE_USERS.evel.id, to_user_id: SERVICE_USERS.mays.id, car: 6, bike: 25, walk: 82, transit: 43 },
            Travel { from_user_id: SERVICE_USERS.kevi.id, to_user_id: SERVICE_USERS.mays.id, car: 17, bike: 62, walk: 0, transit: 77 },
            Travel { from_user_id: SERVICE_USERS.rama.id, to_user_id: SERVICE_USERS.mays.id, car: 20, bike: 73, walk: 0, transit: 81 },
            Travel { from_user_id: SERVICE_USERS.molly.id, to_user_id: SERVICE_USERS.mays.id, car: 2, bike: 3, walk: 11, transit: 0 },
        ],
    };

    #[derive(Debug)]
    pub struct Weight {
        /// The least minutes between two visits to the same service user.
        pub weight_min_same_client_gap_mins: i32,
        /// The price of a visit for two that gets only one carer.
        pub weight_penalty_partial_double_up: i32,
        /// The price of each minute a carer leaves early.
        pub weight_penalty_per_minute_early_leave: i32,
        /// The price of each minute a carer arrives late.
        pub weight_penalty_per_minute_late: i32,
        /// The price of each minute a visit starts outside its earliest and latest start.
        pub weight_penalty_per_minute_permissioned_stretch: i32,
        /// The price of each minute a visit starts away from its ideal start.
        pub weight_penalty_per_minute_start_moved: i32,
        /// The price of each minute of travel.
        pub weight_penalty_per_minute_travel: i32,
        /// The price of one taxi journey.
        pub weight_penalty_per_taxi_journey: i32,
        /// The price of one empty seat on a visit, times the visit's weight.
        pub weight_penalty_uncovered_visit: i32,
    }

    pub const WEIGHT: Weight = Weight {
        /// 3 hours
        weight_min_same_client_gap_mins: 180,
        /// 150,000
        weight_penalty_partial_double_up: 150_000,
        /// 300 a minute
        weight_penalty_per_minute_early_leave: 300,
        /// 200 a minute
        weight_penalty_per_minute_late: 200,
        /// 500 a minute
        weight_penalty_per_minute_permissioned_stretch: 500,
        /// 20 a minute
        weight_penalty_per_minute_start_moved: 20,
        /// 5 a minute
        weight_penalty_per_minute_travel: 5,
        /// 150,000
        weight_penalty_per_taxi_journey: 150_000,
        /// 500,000
        weight_penalty_uncovered_visit: 500_000,
    };

    #[derive(Debug)]
    pub struct Shift {
        /// The user id of the carer the visit is fixed to.
        pub staff_id: u64,
        /// The user id of the service user visited.
        pub user_id: u64,
        /// The day and the part of the day of the visit as one number, day x 5 + part, as a slot's `availability`.
        pub availability: u8,
        /// The fixed start, in minutes from midnight.
        pub start_time: u16,
    }


    /// The visits fixed to a carer. A night visit written here says who did that night: on the day after, that carer starts at the service user's home with the night's hours already worked.
    pub const SHIFTS: &[Shift] = &[
        /// Wednesday night, starts 22:00
        Shift { staff_id: STAFFS.sura.id, user_id: SERVICE_USERS.julliet.id, availability: 14, start_time: 1320 },
        /// Sunday night, starts 22:00
        Shift { staff_id: STAFFS.gab.id, user_id: SERVICE_USERS.julliet.id, availability: 34, start_time: 1320 },
    ];
}

pub mod db_service {
    pub const KIND_OFFSET: usize = 8;

    pub unsafe trait FixedNativeRecord: Copy + Send + Sync + 'static {}

    unsafe impl<T: Copy + Send + Sync + 'static> FixedNativeRecord for T {}

    pub trait DbService {
        /// Save a record by reference. Returns assigned numeric ID.
        async fn create_with_id(&self, record: &[u8]) -> Result<(), &'static str>;

        /// Overwrite a record at an exact ID via O(1) memory offset arithmetic.
        async fn update_with_id(&self, id: u64, record: &[u8]) -> Result<(), &'static str>;

        /// Zero-copy fetch pointing straight into memory (`base_ptr + id * size`).
        async fn id<'a, T: FixedNativeRecord>(&'a self, id: u64) -> Result<Option<T>, &'static str>;

        /// Read up to 1000 contiguous records into a caller-provided output slice.
        async fn limit1000<'a, T: FixedNativeRecord>(
            &'a self,
            kind: u8,
            out_buffer: &mut [std::mem::MaybeUninit<T>; 1000],
        ) -> Result<usize, &'static str>;

        /// Filter records natively using a closure predicate evaluated directly in L1 cache.
        async fn filter1000<'a, T: FixedNativeRecord, F>(
            &'a self,
            kind: u8,
            predicate: F,
            out_buffer: &mut [std::mem::MaybeUninit<T>; 1000],
        ) -> Result<usize, &'static str>
        where
            F: Fn(&T) -> bool + Send + Sync;
    }
}

pub mod id_service {
    pub trait IdService {
        type Error: std::error::Error + Send + Sync + 'static;
        /// Reads current highest sequence ID for entity and returns the next one, 1 if not initialized
        async fn next_id(&self) -> NextId<'_>;
    }

    pub struct NextId<'a> {
        id: tokio::sync::MutexGuard<'a, u64>,
    }

    impl<'a> NextId<'a> {
        pub fn new(current_id: tokio::sync::MutexGuard<'a, u64>) -> Self {
            Self { id: current_id }
        }

        pub fn id(&self) -> u64 {
            *self.id
        }

        pub fn commit(mut self) {
            *self.id += 1;
        }
    }
}

pub mod file {
    use std::convert::Infallible;
    use std::fs::OpenOptions;
    use std::mem;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};
    use memmap2::MmapMut;
    use tokio::sync::Mutex;

    pub struct FileDbService {
        mmap_mut: Mutex<MmapMut>,
        len: AtomicU64,
        current_id: Mutex<u64>,
    }

    impl FileDbService {
        pub async fn new(base_dir: &str, file_name: &str, capacity_bytes: u64) -> Result<Self, std::io::Error> {
            let path = PathBuf::from(base_dir).join(file_name);
            if let Some(parent) = path.parent() {
                if !parent.exists() && !parent.as_os_str().is_empty() {
                    tokio::fs::create_dir_all(parent).await?;
                }
            }

            let file = OpenOptions::new()
                .read(true)
                .write(true)
                .create(true)
                .open(path)?;

            if file.metadata()?.len() < capacity_bytes {
                file.set_len(capacity_bytes)?;
            }

            let mmap_mut = unsafe { MmapMut::map_mut(&file) }?;
            let len = mmap_mut.as_chunks::<64>().0.partition_point(|bytes| bytes != &[0u8; 64]) as u64 * 64;
            let current_id = len / 64;

            Ok(Self {
                mmap_mut: Mutex::new(mmap_mut),
                len: AtomicU64::new(len),
                current_id: Mutex::new(current_id),
            })
        }
    }

    impl super::db_service::DbService for FileDbService {
        /// O(1) Stride Write: Copies the raw byte slice directly from stack memory
        /// into the mapped memory, after the last record.
        async fn create_with_id(&self, record: &[u8]) -> Result<(), &'static str> {
            let mut mmap_mut = self.mmap_mut.lock().await;

            if record.len() != 64 {
                return Err("Unexpected");
            }

            let offset = self.len.load(Ordering::Relaxed);

            if offset + 64 > mmap_mut.len() as u64 {
                return Err("Unexpected");
            }

            mmap_mut[offset as usize..offset as usize + 64].copy_from_slice(record);

            self.len.store(offset + 64, Ordering::Relaxed);

            Ok(())
        }

        async fn update_with_id(&self, id:u64, record: &[u8]) -> Result<(), &'static str> {
            let mut mmap_mut = self.mmap_mut.lock().await;

            if record.len() != 64 {
                return Err("Unexpected");
            }

            let offset = id * 64;

            if offset + 64 > self.len.load(Ordering::Relaxed) {
                return Err("NotFound");
            }

            mmap_mut[offset as usize..offset as usize + 64].copy_from_slice(record);

            Ok(())
        }

        /// Fetch by ID: Reads the record where it sits in the mapped memory,
        /// at `base_ptr + id * size_of::<T>()`, into a value on the stack.
        async fn id<'a, T: super::db_service::FixedNativeRecord>(&'a self, id: u64) -> Result<Option<T>, &'static str> {
            let mmap_mut = self.mmap_mut.lock().await;

            let stride = mem::size_of::<T>() as u64;
            let offset = id * stride;

            if offset + stride > self.len.load(Ordering::Relaxed) {
                return Ok(None);
            }

            Ok(Some(unsafe { std::ptr::read_unaligned(mmap_mut.as_ptr().add(offset as usize) as *const T) }))
        }

        /// Cache-Line Scan: Walks the mapped memory and keeps up to 1000 rows of this kind.
        async fn limit1000<'a, T: super::db_service::FixedNativeRecord>(
            &'a self,
            kind: u8,
            out_buffer: &mut [std::mem::MaybeUninit<T>; 1000],
        ) -> Result<usize, &'static str> {
            let mmap_mut = self.mmap_mut.lock().await;
            let mut count = 0;

            for bytes in mmap_mut[..self.len.load(Ordering::Relaxed) as usize].chunks_exact(mem::size_of::<T>()) {
                if bytes[super::db_service::KIND_OFFSET] != kind {
                    continue;
                }
                out_buffer[count].write(unsafe { std::ptr::read_unaligned(bytes.as_ptr() as *const T) });
                count += 1;
                if count == 1000 {
                    break;
                }
            }

            Ok(count)
        }

        /// Cache-Line Filter: Walks the mapped memory and evaluates closure on each record in place.
        async fn filter1000<'a, T: super::db_service::FixedNativeRecord, F:Fn(&T) -> bool + Send + Sync>(
            &'a self,
            kind: u8,
            predicate: F,
            out_buffer: &mut [std::mem::MaybeUninit<T>; 1000],
        ) -> Result<usize, &'static str> {
            let mmap_mut = self.mmap_mut.lock().await;
            let mut count = 0;

            for bytes in mmap_mut[..self.len.load(Ordering::Relaxed) as usize].chunks_exact(mem::size_of::<T>()) {
                if bytes[super::db_service::KIND_OFFSET] != kind {
                    continue;
                }
                let record = unsafe { &*(bytes.as_ptr() as *const T) };
                if predicate(record) {
                    out_buffer[count].write(*record);
                    count += 1;
                    if count == 1000 {
                        break;
                    }
                }
            }

            Ok(count)
        }
    }

    impl super::id_service::IdService for FileDbService {
        type Error = Infallible;

        async fn next_id(&self) -> super::id_service::NextId<'_> {
            super::id_service::NextId::new(self.current_id.lock().await)
        }
    }
}

pub mod commands {
    pub mod hcl_to_ast {
        use hcl_edit::expr::{Expression, TraversalOperator, UnaryOperator};
        use hcl_edit::structure::{Body, Structure};
        use hcl_edit::template::Element;
        use hcl_edit::Span;
        use serde_json::{json, Value};

        pub fn command(source: &str, out: &mut impl std::io::Write) -> Result<(), &'static str> {
            let parsed = hcl_edit::parser::parse_body(source).map_err(|error| {
                tracing::Span::current().record("message", tracing::field::display(format_args!("the hcl does not parse at line {}: {}", error.location().line(), error.message())));
                "the hcl does not parse"
            })?;
            serde_json::to_writer(out, &body(source, &parsed)?).map_err(|_| "the tree could not be written as json")
        }

        pub fn line(source: &str, name: &impl Span) -> Result<usize, &'static str> {
            let span = name.span().ok_or("a name has no place in the text")?;
            Ok(source[..span.start].bytes().filter(|byte| *byte == b'\n').count() + 1)
        }

        pub fn list<'a>(items: impl Iterator<Item = &'a Expression>) -> Result<Value, &'static str> {
            let mut values = json!([]);
            for item in items {
                values.as_array_mut().ok_or("a list is not a list")?.push(expr(item)?);
            }
            Ok(values)
        }

        pub fn template<'a>(elements: impl Iterator<Item = &'a Element>) -> Result<Value, &'static str> {
            let mut parts = json!([]);
            for element in elements {
                parts.as_array_mut().ok_or("a tpl is not a list")?.push(match (element.as_literal(), element.as_interpolation()) {
                    (Some(literal), _) => json!({ "lit": literal.as_str() }),
                    (_, Some(interpolation)) => json!({ "expr": expr(&interpolation.expr)? }),
                    _ => return Err("a template directive is not supported"),
                });
            }
            Ok(json!({ "tpl": parts }))
        }

        pub fn expr(e: &Expression) -> Result<Value, &'static str> {
            if e.is_null() {
                Ok(json!({ "null": null }))
            } else if let Some(b) = e.as_bool() {
                Ok(json!({ "bool": b }))
            } else if let Some(n) = e.as_number() {
                Ok(json!({ "num": n.as_f64().ok_or("a number is not a float")? }))
            } else if let Some(text) = e.as_str() {
                Ok(json!({ "str": text }))
            } else if let Some(t) = e.as_string_template() {
                template(t.iter())
            } else if let Some(heredoc) = e.as_heredoc_template() {
                template(heredoc.template.iter())
            } else if let Some(items) = e.as_array() {
                Ok(json!({ "list": list(items.iter())? }))
            } else if let Some(entries) = e.as_object() {
                let mut obj = json!([]);
                for (key, value) in entries.iter() {
                    let name = match key.as_ident() {
                        Some(ident) => ident.as_str(),
                        None => key.as_expr().and_then(|k| k.as_str()).ok_or("an object key is neither a name nor text")?,
                    };
                    obj.as_array_mut().ok_or("an obj is not a list")?.push(json!({ "key": name, "expr": expr(value.expr())? }));
                }
                Ok(json!({ "obj": obj }))
            } else if let Some(parenthesis) = e.as_parenthesis() {
                expr(parenthesis.inner())
            } else if let Some(name) = e.as_variable() {
                Ok(json!({ "var": name.as_str() }))
            } else if let Some(call) = e.as_func_call() {
                if !call.name.namespace.is_empty() || call.args.expand_final() {
                    return Err("a namespaced call or an expanded last argument is not supported");
                }
                Ok(json!({ "call": { "name": call.name.name.as_str(), "args": list(call.args.iter())? } }))
            } else if let Some(traversal) = e.as_traversal() {
                traversal.operators.iter().try_fold(expr(&traversal.expr)?, |of, operator| match operator.value() {
                    TraversalOperator::GetAttr(key) => Ok(json!({ "get": { "of": of, "key": key.as_str() } })),
                    TraversalOperator::Index(at) => Ok(json!({ "index": { "of": of, "at": expr(at)? } })),
                    TraversalOperator::LegacyIndex(at) => Ok(json!({ "index": { "of": of, "at": { "num": *at.value() as f64 } } })),
                    TraversalOperator::AttrSplat(_) | TraversalOperator::FullSplat(_) => Err("a splat is not supported"),
                })
            } else if let Some(unary) = e.as_unary_op() {
                Ok(match unary.operator.value() {
                    UnaryOperator::Not => json!({ "not": expr(&unary.expr)? }),
                    UnaryOperator::Neg => json!({ "neg": expr(&unary.expr)? }),
                })
            } else if let Some(binary) = e.as_binary_op() {
                Ok(json!({ "op": { "op": binary.operator.as_str(), "left": expr(&binary.lhs_expr)?, "right": expr(&binary.rhs_expr)? } }))
            } else if let Some(c) = e.as_conditional() {
                Ok(json!({ "cond": { "if": expr(&c.cond_expr)?, "then": expr(&c.true_expr)?, "else": expr(&c.false_expr)? } }))
            } else {
                Err("a for expression is not supported")
            }
        }

        pub fn body(source: &str, parsed: &Body) -> Result<Value, &'static str> {
            let mut items = json!([]);
            for structure in parsed.iter() {
                items.as_array_mut().ok_or("a body is not a list")?.push(match structure {
                    Structure::Attribute(attribute) => json!({ "attr": { "name": attribute.key.as_str(), "line": line(source, &attribute.key)?, "expr": expr(&attribute.value)? } }),
                    Structure::Block(block) => {
                        let mut labels = json!([]);
                        for label in block.labels.iter() {
                            labels.as_array_mut().ok_or("labels are not a list")?.push(json!(label.as_str()));
                        }
                        json!({ "block": { "kind": block.ident.as_str(), "labels": labels, "line": line(source, &block.ident)?, "body": body(source, &block.body)? } })
                    }
                });
            }
            Ok(items)
        }
    }

    pub mod ast_to_hcl {
        use serde_json::Value;

        pub fn command(tree: &[u8], out: &mut impl std::io::Write) -> Result<(), &'static str> {
            let value: Value = serde_json::from_slice(tree).map_err(|error| {
                tracing::Span::current().record("message", tracing::field::display(&error));
                "the tree is not json"
            })?;
            print_body(&value, out, 0)
        }

        pub fn write(out: &mut impl std::io::Write, text: &str) -> Result<(), &'static str> {
            out.write_all(text.as_bytes()).map_err(|_| "the hcl could not be written")
        }

        pub fn indent(out: &mut impl std::io::Write, depth: usize) -> Result<(), &'static str> {
            for _ in 0..depth {
                write(out, "    ")?;
            }
            Ok(())
        }

        pub fn print_text(text: &str, out: &mut impl std::io::Write) -> Result<(), &'static str> {
            for (index, part) in text.split("${").enumerate() {
                if index > 0 {
                    write(out, "$${")?;
                }
                for c in part.chars() {
                    match c {
                        '"' => write(out, "\\\"")?,
                        '\\' => write(out, "\\\\")?,
                        '\n' => write(out, "\\n")?,
                        '\t' => write(out, "\\t")?,
                        _ => out.write_fmt(format_args!("{c}")).map_err(|_| "the hcl could not be written")?,
                    }
                }
            }
            Ok(())
        }

        pub fn print_key(key: &str, out: &mut impl std::io::Write) -> Result<(), &'static str> {
            if hcl_edit::Ident::try_new(key).is_ok() {
                write(out, key)
            } else {
                write(out, "\"")?;
                print_text(key, out)?;
                write(out, "\"")
            }
        }

        pub fn print_expr(expr: &Value, out: &mut impl std::io::Write) -> Result<(), &'static str> {
            if let Some(text) = expr.get("str") {
                write(out, "\"")?;
                print_text(text.as_str().ok_or("a str is not text")?, out)?;
                write(out, "\"")
            } else if let Some(parts) = expr.get("tpl") {
                write(out, "\"")?;
                for part in parts.as_array().ok_or("a tpl is not a list")? {
                    if let Some(lit) = part.get("lit") {
                        print_text(lit.as_str().ok_or("a lit is not text")?, out)?;
                    } else if let Some(inner) = part.get("expr") {
                        write(out, "${")?;
                        print_expr(inner, out)?;
                        write(out, "}")?;
                    } else {
                        return Err("a tpl part is neither lit nor expr");
                    }
                }
                write(out, "\"")
            } else if let Some(n) = expr.get("num") {
                let n = n.as_f64().ok_or("a num is not a number")?;
                if n.fract() == 0.0 && n.abs() < 9007199254740992.0 {
                    out.write_fmt(format_args!("{}", n as i64)).map_err(|_| "the hcl could not be written")
                } else {
                    out.write_fmt(format_args!("{n}")).map_err(|_| "the hcl could not be written")
                }
            } else if let Some(b) = expr.get("bool") {
                write(out, if b.as_bool().ok_or("a bool is not true or false")? { "true" } else { "false" })
            } else if expr.get("null").is_some() {
                write(out, "null")
            } else if let Some(items) = expr.get("list") {
                write(out, "[")?;
                for (index, item) in items.as_array().ok_or("a list is not a list")?.iter().enumerate() {
                    if index > 0 {
                        write(out, ", ")?;
                    }
                    print_expr(item, out)?;
                }
                write(out, "]")
            } else if let Some(entries) = expr.get("obj") {
                write(out, "{ ")?;
                for (index, entry) in entries.as_array().ok_or("an obj is not a list")?.iter().enumerate() {
                    if index > 0 {
                        write(out, ", ")?;
                    }
                    print_key(entry["key"].as_str().ok_or("an obj key is not text")?, out)?;
                    write(out, " = ")?;
                    print_expr(&entry["expr"], out)?;
                }
                write(out, " }")
            } else if let Some(name) = expr.get("var") {
                write(out, name.as_str().ok_or("a var is not text")?)
            } else if let Some(get) = expr.get("get") {
                print_expr(&get["of"], out)?;
                write(out, ".")?;
                write(out, get["key"].as_str().ok_or("a get key is not text")?)
            } else if let Some(index) = expr.get("index") {
                print_expr(&index["of"], out)?;
                write(out, "[")?;
                print_expr(&index["at"], out)?;
                write(out, "]")
            } else if let Some(call) = expr.get("call") {
                write(out, call["name"].as_str().ok_or("a call name is not text")?)?;
                write(out, "(")?;
                for (index, arg) in call["args"].as_array().ok_or("call args are not a list")?.iter().enumerate() {
                    if index > 0 {
                        write(out, ", ")?;
                    }
                    print_expr(arg, out)?;
                }
                write(out, ")")
            } else if let Some(op) = expr.get("op") {
                write(out, "(")?;
                print_expr(&op["left"], out)?;
                write(out, " ")?;
                write(out, op["op"].as_str().ok_or("an op is not text")?)?;
                write(out, " ")?;
                print_expr(&op["right"], out)?;
                write(out, ")")
            } else if let Some(of) = expr.get("not") {
                write(out, "!(")?;
                print_expr(of, out)?;
                write(out, ")")
            } else if let Some(of) = expr.get("neg") {
                write(out, "-(")?;
                print_expr(of, out)?;
                write(out, ")")
            } else if let Some(cond) = expr.get("cond") {
                write(out, "(")?;
                print_expr(&cond["if"], out)?;
                write(out, " ? ")?;
                print_expr(&cond["then"], out)?;
                write(out, " : ")?;
                print_expr(&cond["else"], out)?;
                write(out, ")")
            } else {
                Err("an expression has no known kind")
            }
        }

        pub fn print_body(body: &Value, out: &mut impl std::io::Write, depth: usize) -> Result<(), &'static str> {
            for item in body.as_array().ok_or("a body is not a list")? {
                if let Some(block) = item.get("block") {
                    indent(out, depth)?;
                    write(out, block["kind"].as_str().ok_or("a block has no kind")?)?;
                    for label in block["labels"].as_array().ok_or("a block has no labels")? {
                        write(out, " \"")?;
                        print_text(label.as_str().ok_or("a label is not text")?, out)?;
                        write(out, "\"")?;
                    }
                    if block["body"].as_array().ok_or("a block has no body")?.is_empty() {
                        write(out, " {}\n")?;
                    } else {
                        write(out, " {\n")?;
                        print_body(&block["body"], out, depth + 1)?;
                        indent(out, depth)?;
                        write(out, "}\n")?;
                    }
                } else if let Some(attr) = item.get("attr") {
                    indent(out, depth)?;
                    write(out, attr["name"].as_str().ok_or("an attribute has no name")?)?;
                    write(out, " = ")?;
                    print_expr(&attr["expr"], out)?;
                    write(out, "\n")?;
                } else {
                    return Err("a body item is neither a block nor an attribute");
                }
            }
            Ok(())
        }
    }

    
    pub mod serve {

        use axum::extract::Request;
        use axum::middleware::Next;
        use axum::response::Response;
        use std::sync::OnceLock;
        use std::time::Instant;
        use axum::http::{HeaderName, HeaderValue};
        use axum::Router;
        use tokio::io::AsyncBufReadExt;
        use tower_http::services::{ServeDir, ServeFile};
        use tower_http::set_header::SetResponseHeaderLayer;
        use axum::body::Body;
        use axum::extract::{DefaultBodyLimit, OriginalUri};
        use axum::http::header::{CONNECTION, CONTENT_LENGTH, HOST, TRANSFER_ENCODING};
        use axum::http::StatusCode;
        use axum::response::Redirect;
        use axum::routing::{get, post};
        use tower_http::cors::{Any, CorsLayer};
        use owo_colors::{AnsiColors, OwoColorize};
        use rustls::pki_types::pem::PemObject;
        use rustls::pki_types::{CertificateDer, PrivateKeyDer};
        use tower::ServiceExt;

        pub struct Service {
            pub host: Option<String>,
            pub run: Option<String>,
            pub path: Option<String>,
            pub addr: Option<String>,
            pub ssldir: Option<std::path::PathBuf>,
            pub color: Option<String>,
            pub strip_prefix: bool,
        }

        pub async fn command(
            route: fn() -> Router<AppState>,
            care_database: super::super::file::FileDbService,
            music_database: super::super::file::FileDbService,
            timesheet_database: super::super::file::FileDbService,
            ui_database_url: &str,
            localisation_database_url: &str,
            user_url: &str,
            web_dir: &std::path::Path,
            media_dir: &std::path::Path,
            wp_dir: &std::path::Path,
            php_fpm: &str,
            pg_dir: &std::path::Path,
            frpc_dir: &std::path::Path,
            anthropic_url: &str,
            anthropic_api_key: &str,
            anthropic_model: &str,
        ) -> Result<(), &'static str> {
            let services = vec![
                Service {
                    host: Some("springcarerecruitment.com".to_string()),
                    run: Some("cd $HOME/htmlapps/springcarerecruitment.com && npm start".to_string()),
                    path: None,
                    addr: Some("http://localhost:9001".to_string()),
                    ssldir: Some(std::path::PathBuf::from("/Users/u/sslapps/femi/")),
                    color: Some("bright magenta".to_string()),
                    strip_prefix: false,
                },
                Service {
                    host: Some("femi.market".to_string()),
                    run: None,
                    path: None,
                    addr: None,
                    ssldir: Some(std::path::PathBuf::from("/Users/u/sslapps/femi/")),
                    color: None,
                    strip_prefix: false,
                },
            ];
            let width = services.iter().filter_map(|service| service.host.as_deref()).map(str::len).max().ok_or("no SERVICE_ variable set")?;
            let provider = rustls::crypto::ring::default_provider();
            let mut resolver = rustls::server::ResolvesServerCertUsingSni::new();
            for service in &services {
                let (Some(host), Some(dir)) = (&service.host, &service.ssldir) else { continue };
                for served in [host.clone(), format!("www.{host}")] {
                    let cert_file = dir.join(format!("{served}.crt"));
                    let key_file = dir.join(format!("{served}.key"));
                    let chain = CertificateDer::pem_file_iter(&cert_file)
                        .map_err(|error| {
                            tracing::error!(path = %cert_file.display(), %error, "certificate");
                            "a certificate file could not be read"
                        })?
                        .collect::<Result<Vec<_>, _>>()
                        .map_err(|error| {
                            tracing::error!(path = %cert_file.display(), %error, "certificate");
                            "a certificate file could not be read"
                        })?;
                    let key = PrivateKeyDer::from_pem_file(&key_file).map_err(|error| {
                        tracing::error!(path = %key_file.display(), %error, "certificate key");
                        "a certificate key file could not be read"
                    })?;
                    resolver
                        .add(
                            &served,
                            rustls::sign::CertifiedKey::from_der(chain, key, &provider).map_err(|error| {
                                tracing::error!(host = %served, %error, "certificate");
                                "a certificate does not match its key"
                            })?,
                        )
                        .map_err(|error| {
                            tracing::error!(host = %served, %error, "certificate");
                            "a certificate could not be added for its host"
                        })?;
                    tracing::info!("{served} certificate from {}", cert_file.display());
                }
            }
            let childs = services
                .iter()
                .filter_map(|service| match (&service.host, &service.run) {
                    (Some(host), Some(run)) => Some((host, run, &service.color)),
                    _ => None,
                })
                .map(|(host, run, color)| {
                    let colour = match color {
                        Some(color) => color
                            .parse::<owo_colors::DynColors>()
                            .map_err(|_| {
                                tracing::error!(%host, %color, "colour");
                                "a service's colour is not one owo-colors knows"
                            })?,
                        None => owo_colors::DynColors::Ansi(
                            [AnsiColors::BrightRed, AnsiColors::BrightGreen, AnsiColors::BrightYellow, AnsiColors::BrightBlue, AnsiColors::BrightMagenta, AnsiColors::BrightCyan]
                                [host.bytes().map(usize::from).sum::<usize>() % 6],
                        ),
                    };
                    let mut child = tokio::process::Command::new("sh")
                        .args(["-c", run])
                        .process_group(0)
                        .stdout(std::process::Stdio::piped())
                        .stderr(std::process::Stdio::piped())
                        .kill_on_drop(true)
                        .spawn()
                        .map_err(|error| {
                            tracing::error!(%host, %error, "spawn");
                            "a service could not be started"
                        })?;
                    let prefix = format!("{host:width$} |");
                    let stdout = child.stdout.take().ok_or_else(|| {
                        tracing::error!(%host, "no stdout");
                        "a service has no stdout"
                    })?;
                    let out = prefix.clone();
                    tokio::spawn(async move {
                        let mut lines = tokio::io::BufReader::new(stdout).lines();
                        while let Ok(Some(line)) = lines.next_line().await {
                            println!("{} {line}", out.color(colour));
                        }
                    });
                    let stderr = child.stderr.take().ok_or_else(|| {
                        tracing::error!(%host, "no stderr");
                        "a service has no stderr"
                    })?;
                    tokio::spawn(async move {
                        let mut lines = tokio::io::BufReader::new(stderr).lines();
                        while let Ok(Some(line)) = lines.next_line().await {
                            println!("{} {line}", prefix.color(colour));
                        }
                    });
                    tracing::info!("{host} started `{run}`, pid {:?}", child.id());
                    Ok::<_, &'static str>(child)
                })
                .collect::<Result<Vec<_>, _>>()?;
            let mut config = rustls::ServerConfig::builder_with_provider(std::sync::Arc::new(provider))
                .with_safe_default_protocol_versions()
                .map_err(|error| {
                    tracing::error!(%error, "tls");
                    "the TLS protocol versions could not be set"
                })?
                .with_no_client_auth()
                .with_cert_resolver(std::sync::Arc::new(resolver));
            config.alpn_protocols = vec![b"h2".to_vec(), b"http/1.1".to_vec()];
            let tls = axum_server::tls_rustls::RustlsConfig::from_config(std::sync::Arc::new(config));

            let mut phpfm = phpfm(wp_dir)?;
            let mut frpc = frpc(frpc_dir)?;
            let client = reqwest::Client::new();

            let care_state = AppState {
                database: std::sync::Arc::new(care_database),
                media_dir: media_dir.join("care").to_string_lossy().into_owned(),
                anthropic_url: anthropic_url.to_owned(),
                anthropic_api_key: anthropic_api_key.to_owned(),
                anthropic_model: anthropic_model.to_owned(),
            };
            let music_state = AppState {
                database: std::sync::Arc::new(music_database),
                media_dir: media_dir.join("music").to_string_lossy().into_owned(),
                anthropic_url: anthropic_url.to_owned(),
                anthropic_api_key: anthropic_api_key.to_owned(),
                anthropic_model: anthropic_model.to_owned(),
            };
            let timesheet_state = AppState {
                database: std::sync::Arc::new(timesheet_database),
                media_dir: media_dir.join("timesheet").to_string_lossy().into_owned(),
                anthropic_url: anthropic_url.to_owned(),
                anthropic_api_key: anthropic_api_key.to_owned(),
                anthropic_model: anthropic_model.to_owned(),
            };
            let apps = Router::new()
                .nest("/api/care", route().with_state(care_state.clone()))
                .nest("/api/music", route().with_state(music_state.clone()))
                .nest("/api/timesheet", route().with_state(timesheet_state.clone()))
                .layer(DefaultBodyLimit::max((1024 * 1024) * 30))
                .layer(
                    CorsLayer::new()
                        .allow_origin(Any)
                        .allow_methods(Any)
                        .allow_headers(Any),
                );

            let root = Router::new()
                .merge(apps)
                // .nest("/api/ui", ui_service::commands::serve::start_server(ui_database_url).await?)
                // .nest("/api/localisation", localisation_service::commands::serve::start_server(localisation_database_url).await?)
                .route("/blog", get(|| async { Redirect::temporary("/blog/") }))
                .nest(
                    "/blog/",
                    wordpress_service::commands::serve::start_server(wp_dir, php_fpm).await.map_err(|error| {
                        tracing::error!(%error, "wordpress");
                        "the blog could not be served"
                    })?,
                )
                .merge(web(web_dir, media_dir, care_state, music_state, timesheet_state).await?);

            let root = services.iter().fold(root, |root, service| {
                let (Some(path), Some(addr)) = (&service.path, &service.addr) else { return root };
                let proxy = client.clone();
                let slash = format!("{path}/");
                let target = slash.clone();
                let addr = addr.clone();
                let strip_prefix = service.strip_prefix;
                root.route(path, get(move || async move { Redirect::temporary(&target) }))
                    .nest(&slash, Router::new().fallback(move |request| forward(proxy.clone(), addr.clone(), strip_prefix, request)))
            });

            let services = std::sync::Arc::new(services);
            let router = Router::new().fallback(move |request: Request| {
                let root = root.clone();
                let client = client.clone();
                let services = services.clone();
                async move {
                    let host = match request.uri().authority() {
                        Some(authority) => authority.host().to_string(),
                        None => request
                            .headers()
                            .get(HOST)
                            .ok_or(StatusCode::BAD_REQUEST)?
                            .to_str()
                            .map_err(|_| StatusCode::BAD_REQUEST)?
                            .split(':')
                            .next()
                            .ok_or(StatusCode::BAD_REQUEST)?
                            .to_string(),
                    };
                    match services.iter().find(|service| service.host.as_deref() == Some(host.as_str()) || service.host.as_deref() == host.strip_prefix("www.")) {
                        Some(Service { addr: Some(addr), path: None, .. }) => forward(client, addr.clone(), false, request).await,
                        _ => {
                            let Ok(response) = root.oneshot(request).await;
                            Ok(response)
                        }
                    }
                }
            })
            .layer(axum::middleware::from_fn(log_requests));

            tokio::spawn(
                axum_server::bind("0.0.0.0:80".parse::<std::net::SocketAddr>().map_err(|_| "0.0.0.0:80 is not an address")?).serve(
                    Router::new()
                        .fallback(|request: Request| async move {
                            let host = request.headers().get(HOST).ok_or(StatusCode::BAD_REQUEST)?.to_str().map_err(|_| StatusCode::BAD_REQUEST)?;
                            Ok::<_, StatusCode>(Redirect::permanent(&format!("https://{host}{}", request.uri())))
                        })
                        .into_make_service(),
                ),
            );

            let mut terminate = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()).map_err(|error| {
                tracing::error!(%error, "signal");
                "the terminate signal could not be watched"
            })?;
            tokio::select! {
                served = axum_server::bind_rustls("0.0.0.0:443".parse::<std::net::SocketAddr>().map_err(|_| "0.0.0.0:443 is not an address")?, tls).serve(router.into_make_service_with_connect_info::<std::net::SocketAddr>()) => served.map_err(|error| {
                    tracing::error!(%error, "https");
                    "the HTTPS server stopped"
                })?,
                interrupted = tokio::signal::ctrl_c() => interrupted.map_err(|error| {
                    tracing::error!(%error, "signal");
                    "ctrl-c could not be watched"
                })?,
                _ = terminate.recv() => {}
            }

            tracing::info!("interrupting php-fpm, frpc and every service");
            for pid in [phpfm.id(), frpc.id()].into_iter().flatten() {
                unsafe { libc::kill(pid as libc::pid_t, libc::SIGINT) };
            }
            for pid in childs.iter().filter_map(|child| child.id()) {
                unsafe { libc::kill(-(pid as libc::pid_t), libc::SIGINT) };
            }
            let stopped = async {
                phpfm.wait().await?;
                frpc.wait().await?;
                for mut child in childs {
                    child.wait().await?;
                }
                Ok::<_, std::io::Error>(())
            };
            if tokio::time::timeout(std::time::Duration::from_secs(5), stopped).await.is_err() {
                tracing::warn!("a child is still running after 5 s, killing");
            }
            Ok(())
        }

        async fn forward(client: reqwest::Client, upstream: String, strip_prefix: bool, request: Request) -> Result<Response, StatusCode> {
            let path = match strip_prefix {
                true => request.uri().path_and_query(),
                false => request.extensions().get::<OriginalUri>().and_then(|uri| uri.path_and_query()),
            }
            .map(|path| path.as_str().to_string())
            .ok_or(StatusCode::BAD_REQUEST)?;
            let (parts, body) = request.into_parts();
            let mut upstream_request = client.request(parts.method, format!("{upstream}{path}"));
            for (name, value) in &parts.headers {
                if name != HOST && name != CONTENT_LENGTH && name != TRANSFER_ENCODING && name != CONNECTION {
                    upstream_request = upstream_request.header(name, value);
                }
            }
            let upstream_response = upstream_request
                .body(reqwest::Body::wrap_stream(body.into_data_stream()))
                .send()
                .await
                .map_err(|_| StatusCode::BAD_GATEWAY)?;
            let mut response = Response::builder().status(upstream_response.status());
            for (name, value) in upstream_response.headers() {
                if name != TRANSFER_ENCODING && name != CONNECTION {
                    response = response.header(name, value);
                }
            }
            response.body(Body::from_stream(upstream_response.bytes_stream())).map_err(|_| StatusCode::BAD_GATEWAY)
        }

        async fn gatekeep_media(care_state: AppState, music_state: AppState, timesheet_state: AppState, request: Request, next: Next) -> Response {
            use super::super::asset::AssetListFile;
            use super::super::chat::ChatListPost;
            use super::super::chat::ChatListReply;
            use super::super::db_service::DbService;
            use super::super::ui::UiListInstance;
            use super::super::user::UserListId;
            use axum::response::IntoResponse;
            use axum_extra::headers::HeaderMapExt;
            let bearer = request.headers().typed_get::<axum_extra::headers::Authorization<axum_extra::headers::authorization::Bearer>>();
            let basic = request.headers().typed_get::<axum_extra::headers::Authorization<axum_extra::headers::authorization::Basic>>();
            let path = std::path::Path::new(request.uri().path());
            let html = path.extension().is_some_and(|extension| extension == "html");
            let name = path.file_stem().and_then(|stem| stem.to_str()).map(|stem| stem.parse::<u64>());
            let folder = match path.parent().and_then(|folder| folder.to_str()) {
                Some("/care") => Some(care_state),
                Some("/music") => Some(music_state),
                Some("/timesheet") => Some(timesheet_state),
                _ => None,
            };
            let gated = html || path.extension().is_some_and(|extension| extension == "txt" || extension == "hcl");
            let mut response = next.run(request).await;
            if !gated {
                return response;
            }
            response.headers_mut().insert(axum::http::header::CACHE_CONTROL, axum::http::HeaderValue::from_static("no-cache"));
            let (asset_id, state) = match (name, folder) {
                (Some(Ok(asset_id)), Some(state)) => (asset_id, state),
                (Some(Err(error)), _) => {
                    tracing::Span::current().record("message", tracing::field::display(&error));
                    return (StatusCode::NOT_FOUND, "this text file's name is not an asset id").into_response();
                }
                _ => return (StatusCode::NOT_FOUND, "this text file is in no data file's folder").into_response(),
            };
            let asset = match state.database.id::<AssetListFile>(asset_id).await {
                Ok(Some(asset)) if asset.kind == u16::from(super::super::super::kind::KIND_ASSET_LIST_FILE) => asset,
                Ok(_) => return (StatusCode::NOT_FOUND, "this text file has no asset row").into_response(),
                Err(error) => return (StatusCode::INTERNAL_SERVER_ERROR, error).into_response(),
            };
            if asset.permission == AssetListFile::PERMISSION_PASSWORD {
                use tokio::io::AsyncReadExt;
                let mut password_path = [0u8; 1024];
                let mut unwritten = &mut password_path[..];
                if std::io::Write::write_fmt(&mut unwritten, format_args!("{}/{}-password.txt", state.media_dir, asset_id)).is_err() {
                    return (StatusCode::INTERNAL_SERVER_ERROR, "the password file path is longer than 1,024 bytes").into_response();
                }
                let written = 1024 - unwritten.len();
                let Ok(password_file) = std::str::from_utf8(&password_path[..written]) else {
                    return (StatusCode::INTERNAL_SERVER_ERROR, "the password file path is not utf-8").into_response();
                };
                let mut stored = [0u8; 257];
                let stored_len = match tokio::fs::File::open(password_file).await {
                    Ok(mut file) => match file.read(&mut stored).await {
                        Ok(stored_len) => stored_len,
                        Err(error) => {
                            tracing::Span::current().record("message", tracing::field::display(&error));
                            return (StatusCode::INTERNAL_SERVER_ERROR, "the password file could not be read").into_response();
                        }
                    },
                    Err(error) => {
                        tracing::Span::current().record("message", tracing::field::display(&error));
                        return (StatusCode::INTERNAL_SERVER_ERROR, "the password file could not be opened").into_response();
                    }
                };
                let typed = match &basic {
                    Some(axum_extra::headers::Authorization(basic)) => basic.password().as_bytes(),
                    None => &b""[..],
                };
                if stored_len != 0 && typed == &stored[..stored_len] {
                    return response;
                }
                let Some(bearer) = bearer else {
                    let mut refused = StatusCode::UNAUTHORIZED.into_response();
                    refused.headers_mut().insert(axum::http::header::WWW_AUTHENTICATE, axum::http::HeaderValue::from_static("Basic realm=\"Timesheet\", charset=\"UTF-8\""));
                    return refused;
                };
                let everyone = UserListId::MASK_USER_TYPE_SERVICE_USER | UserListId::MASK_USER_TYPE_STAFF | UserListId::MASK_USER_TYPE_CANDIDATE | UserListId::MASK_USER_TYPE_MANAGEMENT | UserListId::MASK_USER_TYPE_COMPANY;
                return match state.require(bearer.token(), &tracing::Span::current(), everyone, "only a user may get a page").await {
                    Ok(user_list_id) if user_list_id.user_type == UserListId::USER_TYPE_MANAGEMENT || user_list_id.id == asset.user_id => response,
                    Ok(_) => (StatusCode::FORBIDDEN, "only management or the person who saved this page may get it").into_response(),
                    Err(refused) => refused.into_response(),
                };
            }
            let Some(bearer) = bearer else {
                if asset.permission == AssetListFile::PERMISSION_PUBLIC {
                    return response;
                }
                return StatusCode::UNAUTHORIZED.into_response();
            };
            let everyone = UserListId::MASK_USER_TYPE_SERVICE_USER | UserListId::MASK_USER_TYPE_STAFF | UserListId::MASK_USER_TYPE_CANDIDATE | UserListId::MASK_USER_TYPE_MANAGEMENT | UserListId::MASK_USER_TYPE_COMPANY;
            let user_list_id = match state.require(bearer.token(), &tracing::Span::current(), everyone, "only a user may get a text file").await {
                Ok(user_list_id) => user_list_id,
                Err(refused) => return refused.into_response(),
            };
            let mut found: [std::mem::MaybeUninit<UserListId>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let owners = match state.database.filter1000(super::super::super::kind::KIND_USER_LIST_ID, |owner: &UserListId| owner.asset_id == asset_id && asset_id != 0, &mut found).await {
                Ok(owners) => owners,
                Err(error) => return (StatusCode::INTERNAL_SERVER_ERROR, error).into_response(),
            };
            if user_list_id.user_type == UserListId::USER_TYPE_MANAGEMENT || found[..owners].iter().any(|owner| unsafe { owner.assume_init_ref() }.id == user_list_id.id) {
                return response;
            }
            if asset.permission == AssetListFile::PERMISSION_PUBLIC || (asset.permission == AssetListFile::PERMISSION_STAFF && user_list_id.user_type == UserListId::USER_TYPE_STAFF) {
                return response;
            }
            let mut found_instances: [std::mem::MaybeUninit<UiListInstance>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let instances = match state.database.filter1000(super::super::super::kind::KIND_UI_LIST_INSTANCE, |instance: &UiListInstance| instance.asset_id == asset_id, &mut found_instances).await {
                Ok(instances) => instances,
                Err(error) => return (StatusCode::INTERNAL_SERVER_ERROR, error).into_response(),
            };
            if instances > 0 {
                let instance = unsafe { found_instances[0].assume_init_ref() };
                return match AppState::require_owner(&user_list_id, &tracing::Span::current(), instance.user_id, "only management or the user whose instance it is may get this text file") {
                    Ok(()) => response,
                    Err(refused) => refused.into_response(),
                };
            }
            let mut found_replies: [std::mem::MaybeUninit<ChatListReply>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let replies = match state.database.filter1000(super::super::super::kind::KIND_CHAT_LIST_REPLY, |reply: &ChatListReply| reply.asset_id == asset_id, &mut found_replies).await {
                Ok(replies) => replies,
                Err(error) => return (StatusCode::INTERNAL_SERVER_ERROR, error).into_response(),
            };
            let replies = unsafe { std::slice::from_raw_parts(found_replies.as_ptr() as *const ChatListReply, replies) };
            let mut found_posts: [std::mem::MaybeUninit<ChatListPost>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let own_posts = match state.database.filter1000(super::super::super::kind::KIND_CHAT_LIST_POST, |post: &ChatListPost| post.user_id == user_list_id.id && replies.iter().any(|reply| reply.post_id == post.id), &mut found_posts).await {
                Ok(own_posts) => own_posts,
                Err(error) => return (StatusCode::INTERNAL_SERVER_ERROR, error).into_response(),
            };
            if own_posts > 0 {
                return response;
            }
            let mut found_invites: [std::mem::MaybeUninit<super::super::graph::GraphListLink>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let invites = match state.database
                .filter1000(
                    super::super::super::kind::KIND_GRAPH_LIST_LINK,
                    |link: &super::super::graph::GraphListLink| link.link_type == super::super::graph::GraphListLink::LINK_TYPE_CHAT_LIST_POST_RECIPIENT && link.b_id == user_list_id.id && replies.iter().any(|reply| reply.post_id == link.a_id),
                    &mut found_invites,
                )
                .await
            {
                Ok(invites) => invites,
                Err(error) => return (StatusCode::INTERNAL_SERVER_ERROR, error).into_response(),
            };
            if invites > 0 {
                return response;
            }
            (StatusCode::FORBIDDEN, "only management, the person it belongs to, any user when the file is linked for logged-in users, or the owner or an invited person of its chat may get this text file").into_response()
        }

        async fn log_requests(request: Request, next: Next) -> Response {
            let method = request.method().clone();
            let uri = request.uri().clone();
            let ip = match request.extensions().get::<axum::extract::ConnectInfo<std::net::SocketAddr>>() {
                Some(axum::extract::ConnectInfo(address)) => address.ip().to_string(),
                None => "?".to_string(),
            };
            let host = match request
                .headers()
                .get("x-forwarded-host")
                .or_else(|| request.headers().get(axum::http::header::HOST))
                .map(|value| value.to_str())
            {
                Some(Ok(forwarded)) => match forwarded.split(':').next() {
                    Some(first) => first.trim().to_string(),
                    None => "?".to_string(),
                },
                _ => "?".to_string(),
            };

            let start = Instant::now();
            let response = next.run(request).await;
            let duration_ms = start.elapsed().as_millis();
            let status = response.status();

            match status.is_client_error() || status.is_server_error() {
                true => {
                    let (parts, body) = response.into_parts();
                    let bytes = match axum::body::to_bytes(body, usize::MAX).await {
                        Ok(bytes) => bytes,
                        Err(_) => axum::body::Bytes::new(),
                    };
                    let error = String::from_utf8_lossy(&bytes);
                    match status.is_server_error() {
                        true => tracing::event!(
                            tracing::Level::ERROR,
                            path = %uri, host = %host, method = %method,
                            status = status.as_u16(), duration_ms, ip = %ip,
                            error = %error,
                        ),
                        false => tracing::event!(
                            tracing::Level::WARN,
                            path = %uri, host = %host, method = %method,
                            status = status.as_u16(), duration_ms, ip = %ip,
                            error = %error,
                        ),
                    }
                    Response::from_parts(parts, axum::body::Body::from(bytes))
                }
                false => {
                    tracing::event!(
                        tracing::Level::INFO,
                        path = %uri, host = %host, method = %method,
                        status = status.as_u16(), duration_ms, ip = %ip,
                    );
                    response
                }
            }
        }

        pub fn frpc(dir: &std::path::Path) -> Result<tokio::process::Child, &'static str> {
            let mut frpc = tokio::process::Command::new("frpc")
                .args(["-c", "femi.toml"])
                .current_dir(dir)
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .kill_on_drop(true)
                .spawn()
                .map_err(|error| {
                    tracing::error!(%error, "frpc");
                    "frpc could not be started"
                })?;
            let stdout = frpc.stdout.take().ok_or("frpc: no stdout")?;
            tokio::spawn(async move {
                let mut lines = tokio::io::BufReader::new(stdout).lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    println!("{} {line}", "frpc     |".white());
                }
            });
            let stderr = frpc.stderr.take().ok_or("frpc: no stderr")?;
            tokio::spawn(async move {
                let mut lines = tokio::io::BufReader::new(stderr).lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    println!("{} {line}", "frpc     |".white());
                }
            });
            Ok(frpc)
        }

        pub fn phpfm(wordpress: &std::path::Path) -> Result<tokio::process::Child, &'static str> {
            let mut phpfm = tokio::process::Command::new("/opt/homebrew/opt/php/sbin/php-fpm")
                .arg("-F")
                .current_dir(wordpress)
                .stderr(std::process::Stdio::piped())
                .kill_on_drop(true)
                .spawn()
                .map_err(|error| {
                    tracing::error!(%error, "php-fpm");
                    "php-fpm could not be started"
                })?;
            let stderr = phpfm.stderr.take().ok_or("php-fpm: no stderr")?;
            tokio::spawn(async move {
                let mut lines = tokio::io::BufReader::new(stderr).lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    println!("{} {line}", "php-fpm  |".blue());
                }
            });
            Ok(phpfm)
        }

        pub fn spring(dir: &std::path::Path) -> Result<tokio::process::Child, &'static str> {
            let mut spring = tokio::process::Command::new("npm")
                .args(["start"])
                .current_dir(dir)
                .stdout(std::process::Stdio::piped())
                .stderr(std::process::Stdio::piped())
                .kill_on_drop(true)
                .spawn()
                .map_err(|error| {
                    tracing::error!(%error, "spring");
                    "spring could not be started"
                })?;
            let stdout = spring.stdout.take().ok_or("spring: no stdout")?;
            tokio::spawn(async move {
                let mut lines = tokio::io::BufReader::new(stdout).lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    println!("{} {line}", "spring   |".bright_magenta());
                }
            });
            let stderr = spring.stderr.take().ok_or("spring: no stderr")?;
            tokio::spawn(async move {
                let mut lines = tokio::io::BufReader::new(stderr).lines();
                while let Ok(Some(line)) = lines.next_line().await {
                    println!("{} {line}", "spring   |".bright_magenta());
                }
            });
            Ok(spring)
        }

        pub async fn web(web_dir: &std::path::Path, media_dir: &std::path::Path, care_state: AppState, music_state: AppState, timesheet_state: AppState) -> Result<Router, &'static str> {
            let metadata = tokio::fs::metadata(web_dir).await.map_err(|error| {
                tracing::error!(path = %web_dir.display(), %error, "folder");
                "the web folder could not be read"
            })?;
            if !metadata.is_dir() {
                tracing::error!(path = %web_dir.display(), "not a directory");
                return Err("the web folder is not a directory");
            }
            let metadata = tokio::fs::metadata(media_dir).await.map_err(|error| {
                tracing::error!(path = %media_dir.display(), %error, "folder");
                "the media folder could not be read"
            })?;
            if !metadata.is_dir() {
                tracing::error!(path = %media_dir.display(), "not a directory");
                return Err("the media folder is not a directory");
            }
            let media = Router::new()
                .fallback_service(ServeDir::new(media_dir).fallback(ServeFile::new(web_dir.join("index.html"))))
                .layer(axum::middleware::from_fn_with_state(timesheet_state, move |axum::extract::State(timesheet_state): axum::extract::State<AppState>, request: Request, next: Next| gatekeep_media(care_state.clone(), music_state.clone(), timesheet_state.clone(), request, next)));
            Ok(Router::new()
                .fallback_service(ServeDir::new(web_dir).fallback(media))
                .layer(SetResponseHeaderLayer::overriding(
                    HeaderName::from_static("document-isolation-policy"),
                    HeaderValue::from_static("isolate-and-credentialless"),
                )))
        }


        #[derive(Clone)]
        pub struct AppState {
            pub database: std::sync::Arc<super::super::file::FileDbService>,
            pub media_dir: String,
            pub anthropic_url: String,
            pub anthropic_api_key: String,
            pub anthropic_model: String,
        }

        impl AppState {
            pub(crate) async fn require(
                &self,
                token: &str,
                span: &tracing::Span,
                user_type_mask: u8,
                message: &'static str,
            ) -> Result<super::super::user::UserListId, (StatusCode, &'static str)> {
                use super::super::db_service::DbService;
                use super::super::user::UserListId;
                let mut me: UserListId = unsafe { std::mem::zeroed() };
                me.password
                    .get_mut(..token.len())
                    .ok_or_else(|| {
                        span.record("status", 401).record("message", "no user with this password");
                        (StatusCode::UNAUTHORIZED, "no user with this password")
                    })?
                    .copy_from_slice(token.as_bytes());
                let mut found: [std::mem::MaybeUninit<UserListId>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
                let count = self
                    .database
                    .filter1000(super::super::super::kind::KIND_USER_LIST_ID, |user_list_id: &UserListId| user_list_id.passes_filter(&me, (UserListId::OP_EQ as u64) << (3 * UserListId::FIELD_PASSWORD)), &mut found)
                    .await
                    .map_err(|error| {
                        span.record("status", 500).record("message", error);
                        (StatusCode::INTERNAL_SERVER_ERROR, error)
                    })?;
                if count == 0 {
                    span.record("status", 401).record("message", "no user with this password");
                    return Err((StatusCode::UNAUTHORIZED, "no user with this password"));
                }
                let mut user = unsafe { found[0].assume_init_read() };
                user.list_id();
                span.record("user", tracing::field::display(&user.id));
                if user_type_mask & (1 << user.user_type) == 0 {
                    span.record("status", 403).record("message", message);
                    return Err((StatusCode::FORBIDDEN, message));
                }
                Ok(user)
            }

            pub(crate) fn require_owner(
                user_list_id: &super::super::user::UserListId,
                span: &tracing::Span,
                owner_id: u64,
                message: &'static str,
            ) -> Result<(), (StatusCode, &'static str)> {
                if user_list_id.user_type == super::super::user::UserListId::USER_TYPE_MANAGEMENT || user_list_id.id == owner_id {
                    return Ok(());
                }
                span.record("status", 403).record("message", message);
                Err((StatusCode::FORBIDDEN, message))
            }
        }


        pub static ALIBABA_STUDIO_API_LOCK: OnceLock<String> = OnceLock::new();
        pub static ALIBABA_STUDIO_BASE_LOCK: OnceLock<String> = OnceLock::new();
        pub static FAL_KEY_LOCK: OnceLock<String> = OnceLock::new();
        pub static COMFY_KEY_LOCK: OnceLock<String> = OnceLock::new();
        pub static NGROK_AI_LOCK: OnceLock<String> = OnceLock::new();
        pub static NGROK_AI_URL_LOCK: OnceLock<String> = OnceLock::new();
        pub static QWEN_ASR_0_6B_DIR_LOCK: OnceLock<String> = OnceLock::new();

        pub static COMFY_FLUX2_KLEIN_I2I_WORKFLOW_LOCK: OnceLock<String> = OnceLock::new();
        pub static COMFY_FLUX2_DEV_I2I_WORKFLOW_LOCK: OnceLock<String> = OnceLock::new();
        pub static COMFY_LTX2_3A2V_WORKFLOW_LOCK: OnceLock<String> = OnceLock::new();
        pub static SSLPUB_LOCK: OnceLock<String> = OnceLock::new();
        pub static SSLPRIV_LOCK: OnceLock<String> = OnceLock::new();
    }

    pub mod init_ui {
        use super::super::asset::AssetListFile;
        use super::super::db_service::DbService;
        use super::super::id_service::IdService;
        use super::super::super::kind::KIND_ASSET_LIST_FILE;

        pub const STAMP: [u8; 8] = *b"asset_id";

        pub fn screen_id(text: &str) -> Result<Option<u64>, &'static str> {
            let Some(rest) = text.strip_prefix("id = ") else { return Ok(None) };
            let line = rest.split('\n').next().ok_or("a screen's id line is empty")?;
            line.trim_end().parse::<u64>().map(Some).map_err(|_| "a screen's id line is not a number")
        }
        pub const PNG_END: [u8; 12] = [0, 0, 0, 0, b'I', b'E', b'N', b'D', 0xAE, 0x42, 0x60, 0x82];
        pub const JPG_END: [u8; 2] = [0xFF, 0xD9];

        pub fn mime(name: &str) -> Option<u8> {
            if name.ends_with(".png") {
                return Some(AssetListFile::MIME_IMAGE_PNG);
            }
            if name.ends_with(".jpg") {
                return Some(AssetListFile::MIME_IMAGE_JPG);
            }
            if name.ends_with(".mp4") {
                return Some(AssetListFile::MIME_VIDEO_MP4);
            }
            None
        }

        pub async fn command(db_service: &(impl DbService + IdService), media_dir: &str, ui_dir: &std::path::Path, ui_public: &str, asset_dir: &std::path::Path) -> Result<(), &'static str> {
            use tokio_util::bytes::BufMut;
            let assets = std::fs::read_dir(asset_dir).map_err(|error| {
                tracing::error!(%error, asset_dir = %asset_dir.display(), "init_ui");
                "the asset folder does not open"
            })?;
            for found in assets {
                let entry = found.map_err(|error| {
                    tracing::error!(%error, "init_ui");
                    "the asset folder does not read"
                })?;
                let file_name = entry.file_name();
                let name = file_name.to_str().ok_or("an asset file's name is not utf-8")?;
                let Some(file_mime) = mime(name) else { continue };
                let asset_type = match file_mime {
                    AssetListFile::MIME_VIDEO_MP4 => AssetListFile::ASSET_TYPE_VIDEO,
                    _ => AssetListFile::ASSET_TYPE_IMAGE,
                };
                let read = std::fs::read(entry.path()).map_err(|error| {
                    tracing::error!(%error, name, "init_ui");
                    "an asset file does not read"
                })?;
                let (bytes, id): (&[u8], u64) = match file_mime == AssetListFile::MIME_VIDEO_MP4 {
                    true => {
                        let mut at = 0usize;
                        let mut last = 0usize;
                        while at < read.len() {
                            let header = read.get(at..at + 8).ok_or("a video's box header is cut")?;
                            let declared = u32::from_be_bytes(header[..4].try_into().map_err(|_| "a video's box size is not 4 bytes")?) as usize;
                            let size = match declared {
                                0 => read.len() - at,
                                1 => u64::from_be_bytes(read.get(at + 8..at + 16).ok_or("a video's large box size is cut")?.try_into().map_err(|_| "a video's large box size is not 8 bytes")?) as usize,
                                _ => declared,
                            };
                            if size < 8 || at + size > read.len() {
                                return Err("a video's boxes do not end where the file ends");
                            }
                            last = at;
                            at += size;
                        }
                        let tail = &read[last..];
                        match tail.len() == 24 && &tail[4..8] == b"skip" && tail[8..16] == STAMP[..] {
                            true => (&read[..last], u64::from_le_bytes(tail[16..].try_into().map_err(|_| "the stamp is not 8 bytes")?)),
                            false => (&read[..], 0),
                        }
                    }
                    false => {
                        let (content, stamped) = match read.len() >= 16 && read[read.len() - 16..read.len() - 8] == STAMP[..] {
                            true => (&read[..read.len() - 16], u64::from_le_bytes(read[read.len() - 8..].try_into().map_err(|_| "the stamp is not 8 bytes")?)),
                            false => (&read[..], 0),
                        };
                        let end: &[u8] = match file_mime {
                            AssetListFile::MIME_IMAGE_PNG => &PNG_END,
                            _ => &JPG_END,
                        };
                        if !content.ends_with(end) {
                            tracing::error!(name, "init_ui");
                            return Err("a picture does not end with its end marker");
                        }
                        (content, stamped)
                    }
                };
                if id != 0 {
                    if let Some(asset) = db_service.id::<AssetListFile>(id).await? {
                        let mut file_name_bytes = [0u8; 24];
                        let asset_file_name = asset.file_name(&mut file_name_bytes)?;
                        let mut path_bytes = [0u8; 512];
                        let mut unwritten = &mut path_bytes[..];
                        std::io::Write::write_fmt(&mut unwritten, format_args!("{media_dir}/{asset_file_name}")).map_err(|_| "the media path is longer than 512 bytes")?;
                        let written = 512 - unwritten.len();
                        let stored_path = std::str::from_utf8(&path_bytes[..written]).map_err(|_| "the media path is not utf-8")?;
                        match std::fs::read(stored_path) {
                            Ok(stored) if asset.asset_type == asset_type && stored == bytes => continue,
                            _ => {}
                        }
                    }
                }
                let file = AssetListFile::handle_post_list_file(db_service, media_dir, 0, asset_type, file_mime, bytes).await?;
                let mut source = std::fs::OpenOptions::new().write(true).open(entry.path()).map_err(|error| {
                    tracing::error!(%error, name, "init_ui");
                    "an asset file does not open for its stamp"
                })?;
                let skip: [u8; 8] = [0, 0, 0, 24, b's', b'k', b'i', b'p'];
                let header: &[u8] = match file_mime {
                    AssetListFile::MIME_VIDEO_MP4 => &skip,
                    _ => &[],
                };
                source
                    .set_len(bytes.len() as u64)
                    .and_then(|_| std::io::Seek::seek(&mut source, std::io::SeekFrom::End(0)))
                    .and_then(|_| std::io::Write::write_all(&mut source, header))
                    .and_then(|_| std::io::Write::write_all(&mut source, &STAMP))
                    .and_then(|_| std::io::Write::write_all(&mut source, &file.id.to_le_bytes()))
                    .map_err(|error| {
                        tracing::error!(%error, name, "init_ui");
                        "an asset file does not take its stamp"
                    })?;
                tracing::info!(name, asset = file.id, "init_ui installed the asset");
            }
            let stamping = std::fs::read_dir(ui_dir).map_err(|error| {
                tracing::error!(%error, ui_dir = %ui_dir.display(), "init_ui");
                "the ui folder does not open"
            })?;
            for found in stamping {
                let entry = found.map_err(|error| {
                    tracing::error!(%error, "init_ui");
                    "the ui folder does not read"
                })?;
                let file_name = entry.file_name();
                let Some(name) = file_name.to_str().ok_or("a screen file's name is not utf-8")?.strip_suffix(".hcl") else { continue };
                let source = std::fs::read(entry.path()).map_err(|error| {
                    tracing::error!(%error, name, "init_ui");
                    "a screen file does not read"
                })?;
                let text = std::str::from_utf8(&source).map_err(|_| {
                    tracing::error!(name, "init_ui");
                    "a screen file is not utf-8"
                })?;
                let stamped = screen_id(text)?;
                let body = match stamped {
                    Some(id) => {
                        if let Some(asset) = db_service.id::<AssetListFile>(id).await? {
                            if asset.kind == u16::from(KIND_ASSET_LIST_FILE) && asset.mime == AssetListFile::MIME_HCL && asset.user_id == 0 {
                                continue;
                            }
                        }
                        &text[text.find('\n').ok_or("a screen file holds only its id line")? + 1..]
                    }
                    None => text,
                };
                let file = AssetListFile::handle_post_list_file(db_service, media_dir, 0, AssetListFile::ASSET_TYPE_TEXT, AssetListFile::MIME_HCL, &b""[..]).await?;
                let mut stamp = std::fs::File::create(entry.path()).map_err(|error| {
                    tracing::error!(%error, name, "init_ui");
                    "a screen file does not open for its id line"
                })?;
                std::io::Write::write_fmt(&mut stamp, format_args!("id = {}\n", file.id))
                    .and_then(|_| std::io::Write::write_all(&mut stamp, body.as_bytes()))
                    .map_err(|error| {
                        tracing::error!(%error, name, "init_ui");
                        "a screen file does not take its id line"
                    })?;
                tracing::info!(name, asset = file.id, "init_ui gave the screen file its id line");
            }
            let folder = std::fs::read_dir(ui_dir).map_err(|error| {
                tracing::error!(%error, ui_dir = %ui_dir.display(), "init_ui");
                "the ui folder does not open"
            })?;
            for found in folder {
                let entry = found.map_err(|error| {
                    tracing::error!(%error, "init_ui");
                    "the ui folder does not read"
                })?;
                let file_name = entry.file_name();
                let Some(name) = file_name.to_str().ok_or("a screen file's name is not utf-8")?.strip_suffix(".hcl") else { continue };
                let source = std::fs::read(entry.path()).map_err(|error| {
                    tracing::error!(%error, name, "init_ui");
                    "a screen file does not read"
                })?;
                let text = std::str::from_utf8(&source).map_err(|_| {
                    tracing::error!(name, "init_ui");
                    "a screen file is not utf-8"
                })?;
                let id = screen_id(text)?.ok_or("a screen file has no id line after the stamping")?;
                let mut marked = tokio_util::bytes::BytesMut::new().writer();
                let mut parts = text.split("ui(\"");
                std::io::Write::write_all(&mut marked, parts.next().ok_or("a screen text is empty")?.as_bytes()).map_err(|_| "a screen text does not write")?;
                for part in parts {
                    let close = part.find("\")").ok_or("a screen's ui marker is not closed")?;
                    let marked_name = &part[..close];
                    let mut path_bytes = [0u8; 512];
                    let mut unwritten = &mut path_bytes[..];
                    std::io::Write::write_fmt(&mut unwritten, format_args!("{}/{marked_name}.hcl", ui_dir.display())).map_err(|_| "a screen path is longer than 512 bytes")?;
                    let written = 512 - unwritten.len();
                    let path = std::str::from_utf8(&path_bytes[..written]).map_err(|_| "a screen path is not utf-8")?;
                    let named = std::fs::read(path).map_err(|error| {
                        tracing::error!(%error, marked_name, name, "init_ui");
                        "a ui marker names no screen file"
                    })?;
                    let named_id = screen_id(std::str::from_utf8(&named).map_err(|_| "a screen file is not utf-8")?)?.ok_or("a ui marker names a screen file with no id line")?;
                    std::io::Write::write_fmt(&mut marked, format_args!("\"{named_id}\"")).map_err(|_| "a screen text does not write")?;
                    std::io::Write::write_all(&mut marked, part[close + 2..].as_bytes()).map_err(|_| "a screen text does not write")?;
                }
                let marked_bytes = marked.into_inner();
                let marked_text = std::str::from_utf8(&marked_bytes).map_err(|_| "a screen text is not utf-8")?;
                let mut replaced = tokio_util::bytes::BytesMut::new().writer();
                let mut pieces = marked_text.split("${asset(\"");
                std::io::Write::write_all(&mut replaced, pieces.next().ok_or("a screen text is empty")?.as_bytes()).map_err(|_| "a screen text does not write")?;
                for piece in pieces {
                    let close = piece.find("\")}").ok_or("a screen's asset marker is not closed")?;
                    let asset_name = &piece[..close];
                    mime(asset_name).ok_or("a screen names an asset that is not png, jpg or mp4")?;
                    let mut path_bytes = [0u8; 512];
                    let mut unwritten = &mut path_bytes[..];
                    std::io::Write::write_fmt(&mut unwritten, format_args!("{}/{asset_name}", asset_dir.display())).map_err(|_| "the asset path is longer than 512 bytes")?;
                    let written = 512 - unwritten.len();
                    let path = std::str::from_utf8(&path_bytes[..written]).map_err(|_| "the asset path is not utf-8")?;
                    let mut tail = [0u8; 16];
                    let mut file = std::fs::File::open(path).map_err(|error| {
                        tracing::error!(%error, asset_name, name, "init_ui");
                        "a screen names an asset that is not in the asset folder"
                    })?;
                    std::io::Seek::seek(&mut file, std::io::SeekFrom::End(-16))
                        .and_then(|_| std::io::Read::read_exact(&mut file, &mut tail))
                        .map_err(|error| {
                            tracing::error!(%error, asset_name, name, "init_ui");
                            "an asset's stamp does not read"
                        })?;
                    if tail[..8] != STAMP[..] {
                        tracing::error!(asset_name, name, "init_ui");
                        return Err("a screen names an asset that is not installed");
                    }
                    let asset_id = u64::from_le_bytes(tail[8..].try_into().map_err(|_| "the stamp is not 8 bytes")?);
                    std::io::Write::write_fmt(&mut replaced, format_args!("{asset_id}.{}", &asset_name[asset_name.len() - 3..])).map_err(|_| "a screen text does not write")?;
                    std::io::Write::write_all(&mut replaced, piece[close + 3..].as_bytes()).map_err(|_| "a screen text does not write")?;
                }
                let read = replaced.into_inner();
                super::hcl_to_ast::command(std::str::from_utf8(&read).map_err(|_| "a screen text is not utf-8")?, &mut std::io::sink()).map_err(|error| {
                    tracing::error!(error, name, "init_ui");
                    "a screen file does not parse"
                })?;
                let mut asset = db_service.id::<AssetListFile>(id).await?.ok_or("a screen's asset row is missing")?;
                let mut file_name_bytes = [0u8; 24];
                let asset_file_name = asset.file_name(&mut file_name_bytes)?;
                let mut path_bytes = [0u8; 512];
                let mut unwritten = &mut path_bytes[..];
                std::io::Write::write_fmt(&mut unwritten, format_args!("{media_dir}/{asset_file_name}")).map_err(|_| "the media path is longer than 512 bytes")?;
                let written = 512 - unwritten.len();
                let path = std::str::from_utf8(&path_bytes[..written]).map_err(|_| "the media path is not utf-8")?;
                let same = match std::fs::read(path) {
                    Ok(stored) => stored == read,
                    Err(_) => false,
                };
                if !same {
                    AssetListFile::handle_put_list_file(db_service, media_dir, 0, id, AssetListFile::ASSET_TYPE_TEXT, AssetListFile::MIME_HCL, &read[..]).await?;
                    tracing::info!(name, asset = id, "init_ui updated the screen file");
                }
                let permission = match ui_public.split(',').any(|public| public == name) {
                    true => AssetListFile::PERMISSION_PUBLIC,
                    false => AssetListFile::PERMISSION_STAFF,
                };
                if asset.permission != permission {
                    asset.permission = permission;
                    db_service.update_with_id(id, unsafe { std::slice::from_raw_parts((&asset as *const AssetListFile) as *const u8, 64) }).await?;
                    tracing::info!(name, asset = id, permission, "init_ui set the screen file's permission");
                }
            }
            Ok(())
        }
    }

    pub mod init_geo {
        use super::super::db_service::DbService;
        use super::super::geo::GeoListGeo;
        use super::super::id_service::IdService;
        use super::super::super::kind::KIND_GEO_LIST_GEO;

        pub async fn command(
            db_service: &(impl DbService + IdService),
            files: &[std::path::PathBuf],
            postcode: &str,
            lat: &str,
            long: &str,
            country: [u8; 2],
        ) -> Result<(), &'static str> {
            let mut written = 0;
            let mut skipped = 0;
            for file in files {
                let mut reader = csv::Reader::from_path(file).map_err(|error| {
                    tracing::error!(path = %file.display(), %error, "postcode file");
                    "a postcode file could not be opened"
                })?;
                let headers = reader.headers().map_err(|error| {
                    tracing::error!(path = %file.display(), %error, "postcode file");
                    "a postcode file has no header line"
                })?;
                let column = |name: &str| {
                    headers.iter().position(|header| header == name).ok_or_else(|| {
                        tracing::error!(path = %file.display(), field = name, "postcode file");
                        "a postcode file has no such field"
                    })
                };
                let (postcode_index, lat_index, long_index) = (column(postcode)?, column(lat)?, column(long)?);
                for record in reader.records() {
                    let record = record.map_err(|error| {
                        tracing::error!(path = %file.display(), %error, "postcode file");
                        "a postcode file row could not be read"
                    })?;
                    let latitude: f64 = record[lat_index].parse().map_err(|error| {
                        tracing::error!(path = %file.display(), field = lat, value = &record[lat_index], %error, "postcode file");
                        "a latitude is not a number"
                    })?;
                    let longitude: f64 = record[long_index].parse().map_err(|error| {
                        tracing::error!(path = %file.display(), field = long, value = &record[long_index], %error, "postcode file");
                        "a longitude is not a number"
                    })?;
                    if !(-90.0..=90.0).contains(&latitude) || !(-180.0..=180.0).contains(&longitude) {
                        skipped += 1;
                        continue;
                    }
                    let key = record[postcode_index].chars().filter(|character| !character.is_whitespace()).collect::<String>();
                    let mut postcode_bytes = [0u8; 10];
                    postcode_bytes
                        .get_mut(..key.len())
                        .ok_or_else(|| {
                            tracing::error!(path = %file.display(), field = postcode, value = %key, "postcode file");
                            "a postcode is longer than 10 bytes"
                        })?
                        .copy_from_slice(key.as_bytes());
                    let next_id = db_service.next_id().await;
                    let mut geo: GeoListGeo = unsafe { std::mem::zeroed() };
                    geo.id = next_id.id();
                    geo.kind = u16::from(KIND_GEO_LIST_GEO);
                    geo.lat = latitude;
                    geo.long = longitude;
                    geo.country = country;
                    geo.postcode = postcode_bytes;
                    db_service.create_with_id(unsafe { std::slice::from_raw_parts((&geo as *const GeoListGeo) as *const u8, std::mem::size_of::<GeoListGeo>()) }).await.map_err(|error| {
                        tracing::error!(path = %file.display(), error, "postcode file");
                        "a postcode could not be written"
                    })?;
                    next_id.commit();
                    written += 1;
                }
            }
            println!("{written} postcodes written, {skipped} rows without a coordinate skipped");
            Ok(())
        }

    }

    pub mod extract_asset {
        use id3::TagLike;

        use super::super::asset::AssetListFile;
        use super::super::db_service::DbService;
        use super::super::music::MusicExtractAssetDto;
        use super::super::super::kind::KIND_ASSET_LIST_FILE;

        pub async fn command(
            db_service: &impl DbService,
            media_dir: &str,
            asset_id: u64,
            extract_type: u8,
        ) -> Result<Vec<u8>, &'static str> {
            let song = match db_service.id::<AssetListFile>(asset_id).await? {
                Some(song) if song.kind == u16::from(KIND_ASSET_LIST_FILE) => song,
                _ => return Err("no file"),
            };
            let mut file_name_bytes = [0u8; 24];
            let file_name = song.file_name(&mut file_name_bytes)?;
            let tag = id3::Tag::read_from_path(std::path::Path::new(media_dir).join(file_name)).map_err(|error| {
                tracing::Span::current().record("message", tracing::field::display(&error));
                "failed to read ID3 tag"
            })?;
            match extract_type {
                MusicExtractAssetDto::EXTRACT_TYPE_IMAGE => match tag.pictures().find(|picture| picture.picture_type == id3::frame::PictureType::CoverFront) {
                    Some(picture) => Ok(picture.data.clone()),
                    None => Err("no front-cover picture in this file"),
                },
                MusicExtractAssetDto::EXTRACT_TYPE_GENRE => match tag.genre_parsed() {
                    Some(genre) => Ok(genre.into_owned().into_bytes()),
                    None => Err("no genre to extract from this song"),
                },
                MusicExtractAssetDto::EXTRACT_TYPE_LYRICS => match (tag.synchronised_lyrics().next(), tag.lyrics().next()) {
                    (Some(synchronised_lyrics), _) => {
                        let lines = synchronised_lyrics
                            .content
                            .chunk_by(|(_, text), _| !(text.contains('\n') && text.trim().is_empty()))
                            .map(|line| {
                                line.iter()
                                    .enumerate()
                                    .filter(|(_, (_, text))| !text.trim().is_empty())
                                    .map(|(index, (start, text))| {
                                        let end = match line.get(index + 1) {
                                            Some((next, _)) => *next,
                                            None => start + MusicExtractAssetDto::LAST_END_MS,
                                        };
                                        format!("{start}{part}{end}{part}{text}", part = char::from(MusicExtractAssetDto::SEPARATOR_PART)).into_bytes()
                                    })
                                    .collect::<Vec<_>>()
                                    .join(&[MusicExtractAssetDto::SEPARATOR_WORD][..])
                            })
                            .filter(|line| !line.is_empty())
                            .collect::<Vec<_>>()
                            .join(&[MusicExtractAssetDto::SEPARATOR_LINE][..]);
                        Ok([&[MusicExtractAssetDto::HEADER_SYLT][..], &lines[..]].concat())
                    }
                    (None, Some(lyrics)) => Ok([&[MusicExtractAssetDto::HEADER_USLT][..], lyrics.text.as_bytes()].concat()),
                    (None, None) => Err("no lyrics to extract from this song"),
                },
                _ => Err("unknown extract type"),
            }
        }
    }

    pub mod build_web {
        pub async fn command(root_dir: &std::path::Path) -> Result<(), &'static str> {
            let status = tokio::process::Command::new(root_dir.join("gradlew"))
                .current_dir(root_dir)
                .args([":app:webApp:wasmJsBrowserDistribution"])
                .status()
                .await
                .map_err(|error| {
                    tracing::error!(%error, "gradlew");
                    "gradlew could not be run"
                })?;
            status.success().then_some(()).ok_or_else(|| {
                tracing::error!(%status, "gradlew wasmJsBrowserDistribution");
                "gradlew wasmJsBrowserDistribution failed"
            })?;
            Ok(())
        }
    }

    pub mod ai_rota {
        use std::fmt::Write;

        use chrono::Timelike;

        use super::super::asset::AssetListFile;
        use super::super::care::CareListRota;
        use super::super::care::CareListShift;
        use super::super::care::CareListSlot;
        use super::super::care::CareListWhitelist;
        use super::super::care::CareValidateRotaDto;
        use super::super::db_service::DbService;
        use super::super::id_service::IdService;
        use super::super::user::UserListId;
        use super::super::user::UserListMeta;
        use super::super::user::UserListPersonal;
        use super::super::super::kind::KIND_ASSET_LIST_FILE;
        use super::super::super::kind::KIND_CARE_LIST_ROTA;
        use super::super::super::kind::KIND_CARE_LIST_SHIFT;
        use super::super::super::kind::KIND_CARE_LIST_SLOT;
        use super::super::super::kind::KIND_CARE_LIST_WHITELIST;
        use super::super::super::kind::KIND_USER_LIST_ID;
        use super::super::super::kind::KIND_USER_LIST_META;
        use super::super::super::kind::KIND_USER_LIST_PERSONAL;

        const MAX_PROMPT_BYTES: usize = 65536;
        const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
        const PARTS: [&str; 5] = ["morning", "lunch", "tea", "evening", "night"];
        const WRITE_FAILED: &str = "the rota could not be written as text";
        const SYSTEM: &str = "You help a care manager with one day of a care rota. You are given the day's carers, visits and shifts. Answer questions from that data and from the tools. Change the rota only through the tools, and only when the manager asks for a change. A change is a proposal: nothing is saved until the manager saves it. After every change read the validator's verdict in the tool result, and when your change broke a rule, try to repair it. You cannot remove a shift. Times are 24 hour clock times written HH:MM. When you are done, answer in one or two short plain sentences: what you changed, or the answer to the question. Name people by their names, never by their ids.";

        pub async fn command(
            db_service: &(impl DbService + IdService),
            media_dir: &str,
            anthropic_url: &str,
            anthropic_api_key: &str,
            anthropic_model: &str,
            user_id: u64,
            asset_id: u64,
            rota_id: u64,
            availability: u8,
        ) -> Result<Vec<u8>, &'static str> {
            if anthropic_api_key.is_empty() {
                return Err("ANTHROPIC_API_KEY is not set");
            }
            if availability >= 35 {
                return Err("availability is not a part of a week");
            }
            let day = availability / 5;
            let prompt_file = match db_service.id::<AssetListFile>(asset_id).await? {
                Some(file) if file.kind == u16::from(KIND_ASSET_LIST_FILE) && file.asset_type == AssetListFile::ASSET_TYPE_TEXT && file.user_id == user_id => file,
                _ => return Err("no text file of this user"),
            };
            let mut file_name_bytes = [0u8; 24];
            let file_name = prompt_file.file_name(&mut file_name_bytes)?;
            let prompt = tokio::fs::read_to_string(std::path::Path::new(media_dir).join(file_name)).await.map_err(|error| {
                tracing::Span::current().record("message", tracing::field::display(&error));
                "failed to read the prompt file"
            })?;
            if prompt.trim().is_empty() || prompt.len() > MAX_PROMPT_BYTES {
                return Err("the prompt is empty or longer than 65,536 bytes");
            }
            let rota = match db_service.id::<CareListRota>(rota_id).await? {
                Some(rota) if rota.kind == u16::from(KIND_CARE_LIST_ROTA) => rota,
                _ => return Err("no rota"),
            };

            let mut found_slots: [std::mem::MaybeUninit<CareListSlot>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let slot_count = db_service.filter1000(KIND_CARE_LIST_SLOT, |slot: &CareListSlot| slot.availability / 5 == day, &mut found_slots).await?;
            let slots = unsafe { std::slice::from_raw_parts(found_slots.as_ptr() as *const CareListSlot, slot_count) };
            let mut found_staffs: [std::mem::MaybeUninit<UserListId>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let staff_count = db_service.filter1000(KIND_USER_LIST_ID, |id: &UserListId| id.user_type == UserListId::USER_TYPE_STAFF, &mut found_staffs).await?;
            let staffs = unsafe { std::slice::from_raw_parts(found_staffs.as_ptr() as *const UserListId, staff_count) };
            let mut found_metas: [std::mem::MaybeUninit<UserListMeta>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let meta_count = db_service
                .filter1000(KIND_USER_LIST_META, |meta: &UserListMeta| meta.availability >> (day * 5) & 0x1f != 0 && staffs.iter().any(|staff| staff.id == meta.user_id), &mut found_metas)
                .await?;
            let metas = unsafe { std::slice::from_raw_parts(found_metas.as_ptr() as *const UserListMeta, meta_count) };
            let mut found_personals: [std::mem::MaybeUninit<UserListPersonal>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let personal_count = db_service.limit1000(KIND_USER_LIST_PERSONAL, &mut found_personals).await?;
            let personals = unsafe { std::slice::from_raw_parts(found_personals.as_ptr() as *const UserListPersonal, personal_count) };
            let mut found_whitelists: [std::mem::MaybeUninit<CareListWhitelist>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let mut found_shifts: [std::mem::MaybeUninit<CareListShift>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let mut shift_count = db_service.filter1000(KIND_CARE_LIST_SHIFT, |shift: &CareListShift| shift.rota_id == rota_id, &mut found_shifts).await?;
            if slot_count == 1000 || staff_count == 1000 || meta_count == 1000 || personal_count == 1000 || shift_count == 1000 {
                return Err("a read of 1,000 records is cut short");
            }

            let name = |user_id: u64| match personals.iter().find(|personal| personal.user_id == user_id) {
                Some(personal) => [&personal.first_name, &personal.last_name]
                    .map(|bytes| match bytes.split(|byte| *byte == 0).next() {
                        Some(part) => String::from_utf8_lossy(part).into_owned(),
                        None => String::new(),
                    })
                    .join(" "),
                None => String::from("no name"),
            };
            let mut context = String::new();
            write!(context, "Day: {}\n\nCarers working this day, as carer id, name, parts worked:\n", DAYS[usize::from(day)]).map_err(|_| WRITE_FAILED)?;
            for meta in metas {
                write!(context, "{}, {},", meta.user_id, name(meta.user_id)).map_err(|_| WRITE_FAILED)?;
                for part in 0..5u8 {
                    if meta.availability >> (day * 5 + part) & 1 != 0 {
                        write!(context, " {}", PARTS[usize::from(part)]).map_err(|_| WRITE_FAILED)?;
                    }
                }
                context.push('\n');
            }
            context.push_str("\nVisits of this day, as slot id, service user, part, earliest start, latest start, minutes long, carers needed:\n");
            for slot in slots {
                write!(
                    context,
                    "{}, {}, {}, {:02}:{:02}, {:02}:{:02}, {}, {}\n",
                    slot.id,
                    name(slot.user_id),
                    PARTS[usize::from(slot.availability % 5)],
                    slot.earliest_start / 60,
                    slot.earliest_start % 60,
                    slot.latest_start / 60,
                    slot.latest_start % 60,
                    slot.duration_mins,
                    slot.staffs_required,
                )
                .map_err(|_| WRITE_FAILED)?;
            }
            context.push_str("\nShifts of this day, as slot id, carer id, start, end:\n");
            for shift in unsafe { std::slice::from_raw_parts(found_shifts.as_ptr() as *const CareListShift, shift_count) } {
                if slots.iter().any(|slot| slot.id == shift.slot_id) {
                    write!(context, "{}, {}, {:02}:{:02}, {:02}:{:02}\n", shift.slot_id, shift.staff_id, shift.start_time / 3600, shift.start_time % 3600 / 60, shift.end_time / 3600, shift.end_time % 3600 / 60).map_err(|_| WRITE_FAILED)?;
                }
            }
            write!(
                context,
                "\nThe validator says: {}\n{}\nThe conversation so far, oldest line first. Answer its last Manager line. A change an earlier Assistant line names is in the rota only when the shifts above show it.\n{}",
                match super::validate_rota::command(db_service, user_id, CareValidateRotaDto::SAVE_FALSE, unsafe { std::slice::from_raw_parts(found_shifts.as_ptr() as *const CareListShift, shift_count) }).await {
                    Ok(_) => "OK",
                    Err(error) => error,
                },
                match rota.timestamp {
                    0 => "",
                    _ => "\nThis rota is published and cannot be changed.\n",
                },
                prompt.trim(),
            )
            .map_err(|_| WRITE_FAILED)?;

            let list_permitted_staff = serde_json::json!({
                "name": "list_permitted_staff",
                "description": "List the ids of the carers who are permitted to do one visit.",
                "input_schema": {
                    "type": "object",
                    "properties": { "slot_id": { "type": "integer", "description": "The visit's slot id." } },
                    "required": ["slot_id"],
                },
            });
            let tools = match rota.timestamp {
                0 => serde_json::json!([
                    list_permitted_staff,
                    {
                        "name": "set_shift",
                        "description": "Put a carer on a visit from a start time to an end time. If that carer already has a shift on that visit, its times are changed. Answers with the validator's verdict on the whole rota.",
                        "input_schema": {
                            "type": "object",
                            "properties": {
                                "slot_id": { "type": "integer", "description": "The visit's slot id." },
                                "staff_id": { "type": "integer", "description": "The carer's id." },
                                "start_time": { "type": "string", "description": "When the carer starts, HH:MM." },
                                "end_time": { "type": "string", "description": "When the carer leaves, HH:MM." },
                            },
                            "required": ["slot_id", "staff_id", "start_time", "end_time"],
                        },
                    },
                    {
                        "name": "replace_staff",
                        "description": "Give one carer's shift on a visit to another carer, keeping its times. Answers with the validator's verdict on the whole rota.",
                        "input_schema": {
                            "type": "object",
                            "properties": {
                                "slot_id": { "type": "integer", "description": "The visit's slot id." },
                                "staff_id": { "type": "integer", "description": "The carer who has the shift now." },
                                "new_staff_id": { "type": "integer", "description": "The carer who takes it over." },
                            },
                            "required": ["slot_id", "staff_id", "new_staff_id"],
                        },
                    },
                ]),
                _ => serde_json::json!([list_permitted_staff]),
            };

            let (_, answer) = super::ai_loop::command(
                anthropic_url,
                anthropic_api_key,
                anthropic_model,
                SYSTEM,
                &tools,
                vec![serde_json::json!({ "role": "user", "content": context })],
                (&mut found_whitelists, &mut found_shifts, &mut shift_count),
                |mut draft, name: String, input: serde_json::Value| async move {
                    let (found_whitelists, found_shifts, shift_count) = (&mut *draft.0, &mut *draft.1, &mut *draft.2);
                    let called: Result<String, &'static str> = match (name.as_str(), rota.timestamp) {
                        ("list_permitted_staff", _) => match input["slot_id"].as_u64() {
                            Some(slot_id) if slots.iter().any(|slot| slot.id == slot_id) => {
                                let whitelist_count = db_service
                                    .filter1000(KIND_CARE_LIST_WHITELIST, |whitelist: &CareListWhitelist| whitelist.b_kind == CareListWhitelist::B_KIND_SHIFT && whitelist.b_id == slot_id, found_whitelists)
                                    .await;
                                match whitelist_count {
                                    Ok(whitelist_count) => {
                                        let mut text = String::from("carer ids permitted on this visit:");
                                        found_whitelists[..whitelist_count]
                                            .iter()
                                            .try_for_each(|whitelist| write!(text, " {}", unsafe { whitelist.assume_init_ref() }.staff_id))
                                            .map_err(|_| WRITE_FAILED)
                                            .map(|()| text)
                                    }
                                    Err(error) => Err(error),
                                }
                            }
                            _ => Err("slot_id is not a visit of this day"),
                        },
                        ("set_shift", 0) => match (
                            input["slot_id"].as_u64(),
                            input["staff_id"].as_u64(),
                            input["start_time"].as_str().map(|text| chrono::NaiveTime::parse_from_str(text, "%H:%M")),
                            input["end_time"].as_str().map(|text| chrono::NaiveTime::parse_from_str(text, "%H:%M")),
                        ) {
                            (Some(slot_id), Some(staff_id), Some(Ok(start)), Some(Ok(end))) => {
                                let shifts = unsafe { std::slice::from_raw_parts_mut(found_shifts.as_mut_ptr() as *mut CareListShift, *shift_count) };
                                match shifts.iter_mut().find(|shift| shift.slot_id == slot_id && shift.staff_id == staff_id) {
                                    _ if !slots.iter().any(|slot| slot.id == slot_id) => Err("slot_id is not a visit of this day"),
                                    _ if !metas.iter().any(|meta| meta.user_id == staff_id) => Err("staff_id is not a carer working this day"),
                                    _ if start >= end => Err("start_time must be before end_time"),
                                    Some(shift) => {
                                        shift.start_time = start.num_seconds_from_midnight();
                                        shift.end_time = end.num_seconds_from_midnight();
                                        Ok(String::new())
                                    }
                                    None if *shift_count == 1000 => Err("the rota is full"),
                                    None => {
                                        let mut shift: CareListShift = unsafe { std::mem::zeroed() };
                                        shift.kind = u16::from(KIND_CARE_LIST_SHIFT);
                                        shift.rota_id = rota_id;
                                        shift.staff_id = staff_id;
                                        shift.slot_id = slot_id;
                                        shift.start_time = start.num_seconds_from_midnight();
                                        shift.end_time = end.num_seconds_from_midnight();
                                        shift.status = CareListShift::STATUS_TRUE;
                                        found_shifts[*shift_count].write(shift);
                                        *shift_count += 1;
                                        Ok(String::new())
                                    }
                                }
                            }
                            _ => Err("set_shift takes slot_id, staff_id, and start_time and end_time as HH:MM"),
                        },
                        ("replace_staff", 0) => match (input["slot_id"].as_u64(), input["staff_id"].as_u64(), input["new_staff_id"].as_u64()) {
                            (Some(slot_id), Some(staff_id), Some(new_staff_id)) => {
                                let shifts = unsafe { std::slice::from_raw_parts_mut(found_shifts.as_mut_ptr() as *mut CareListShift, *shift_count) };
                                match shifts.iter().position(|shift| shift.slot_id == slot_id && shift.staff_id == staff_id) {
                                    _ if !slots.iter().any(|slot| slot.id == slot_id) => Err("slot_id is not a visit of this day"),
                                    _ if !metas.iter().any(|meta| meta.user_id == new_staff_id) => Err("new_staff_id is not a carer working this day"),
                                    _ if shifts.iter().any(|shift| shift.slot_id == slot_id && shift.staff_id == new_staff_id) => Err("new_staff_id already has a shift on this visit"),
                                    Some(position) => {
                                        shifts[position].staff_id = new_staff_id;
                                        Ok(String::new())
                                    }
                                    None => Err("staff_id has no shift on this visit"),
                                }
                            }
                            _ => Err("replace_staff takes slot_id, staff_id and new_staff_id"),
                        },
                        _ => Err("no such tool"),
                    };
                    let outcome = match called {
                        Ok(text) if text.is_empty() => Ok([
                            "done. The validator says: ",
                            match super::validate_rota::command(db_service, user_id, CareValidateRotaDto::SAVE_FALSE, unsafe { std::slice::from_raw_parts(found_shifts.as_ptr() as *const CareListShift, *shift_count) }).await {
                                Ok(_) => "OK",
                                Err(error) => error,
                            },
                        ]
                        .concat()),
                        called => called,
                    };
                    (draft, outcome)
                },
            )
            .await?;

            let mut bytes = Vec::with_capacity((answer.len() / 64 + 1) * 64 + shift_count * 64);
            bytes.extend_from_slice(answer.as_bytes());
            bytes.resize((answer.len() / 64 + 1) * 64, 0);
            bytes.extend_from_slice(unsafe { std::slice::from_raw_parts(found_shifts.as_ptr() as *const u8, shift_count * 64) });
            Ok(bytes)
        }
    }

    pub mod ai_loop {
        const ANTHROPIC_VERSION: &str = "2023-06-01";
        const MAX_TOKENS: u32 = 8192;
        const MAX_TURNS: u8 = 8;
        const TIMEOUT_SECONDS: u64 = 120;

        pub async fn command<State, Called: std::future::Future<Output = (State, Result<String, &'static str>)>>(
            anthropic_url: &str,
            anthropic_api_key: &str,
            anthropic_model: &str,
            system: &str,
            tools: &serde_json::Value,
            mut messages: Vec<serde_json::Value>,
            mut state: State,
            mut tool: impl FnMut(State, String, serde_json::Value) -> Called,
        ) -> Result<(State, String), &'static str> {
            let client = reqwest::Client::new();
            let mut turn = 0;
            loop {
                if turn == MAX_TURNS {
                    return Err("the model did not finish within 8 turns");
                }
                turn += 1;
                let response = client
                    .post([anthropic_url, "/v1/messages"].concat())
                    .header("x-api-key", anthropic_api_key)
                    .header("anthropic-version", ANTHROPIC_VERSION)
                    .header("content-type", "application/json")
                    .timeout(std::time::Duration::from_secs(TIMEOUT_SECONDS))
                    .body(serde_json::json!({ "model": anthropic_model, "max_tokens": MAX_TOKENS, "cache_control": { "type": "ephemeral" }, "system": system, "tools": tools, "messages": messages }).to_string())
                    .send()
                    .await
                    .map_err(|error| {
                        tracing::Span::current().record("message", tracing::field::display(&error));
                        "the model could not be reached"
                    })?;
                let status = response.status();
                let body = response.bytes().await.map_err(|error| {
                    tracing::Span::current().record("message", tracing::field::display(&error));
                    "the model's answer could not be read"
                })?;
                if !status.is_success() {
                    tracing::Span::current().record("message", tracing::field::display(format_args!("{status}: {}", String::from_utf8_lossy(&body))));
                    return Err("the model refused the request");
                }
                let reply: serde_json::Value = serde_json::from_slice(&body).map_err(|error| {
                    tracing::Span::current().record("message", tracing::field::display(&error));
                    "the model's answer is not JSON"
                })?;
                let content = match reply["content"].as_array() {
                    Some(content) => content,
                    None => return Err("the model's answer has no content"),
                };
                if reply["stop_reason"] != "tool_use" {
                    if reply["stop_reason"] == "max_tokens" {
                        return Err("the model's answer was cut off at the token limit");
                    }
                    let answer = content.iter().filter_map(|block| block["text"].as_str()).collect::<Vec<_>>().join("\n");
                    if answer.contains('\0') {
                        return Err("the model's answer holds a zero byte");
                    }
                    return Ok((state, answer));
                }
                let mut results = Vec::new();
                for block in content.iter().filter(|block| block["type"] == "tool_use") {
                    let outcome = match block["name"].as_str() {
                        Some(name) => {
                            let (kept, outcome) = tool(state, name.to_string(), block["input"].clone()).await;
                            state = kept;
                            outcome
                        }
                        None => Err("the tool call has no name"),
                    };
                    results.push(match outcome {
                        Ok(text) => serde_json::json!({ "type": "tool_result", "tool_use_id": block["id"], "content": text }),
                        Err(error) => serde_json::json!({ "type": "tool_result", "tool_use_id": block["id"], "content": error, "is_error": true }),
                    });
                }
                messages.push(serde_json::json!({ "role": "assistant", "content": content }));
                messages.push(serde_json::json!({ "role": "user", "content": results }));
            }
        }
    }

    pub mod ai_clock_in {
        use std::fmt::Write;

        use super::super::asset::AssetListFile;
        use super::super::care::CareListShift;
        use super::super::care::CareListSlot;
        use super::super::chat::ChatListPost;
        use super::super::chat::ChatListReply;
        use super::super::db_service::DbService;
        use super::super::geo::GeoListGeo;
        use super::super::graph::GraphListLink;
        use super::super::id_service::IdService;
        use super::super::user::UserListId;
        use super::super::super::kind::KIND_ASSET_LIST_FILE;
        use super::super::super::kind::KIND_CARE_LIST_SHIFT;
        use super::super::super::kind::KIND_CARE_LIST_SLOT;
        use super::super::super::kind::KIND_CHAT_LIST_POST;
        use super::super::super::kind::KIND_CHAT_LIST_REPLY;
        use super::super::super::kind::KIND_GEO_LIST_GEO;
        use super::super::super::kind::KIND_GRAPH_LIST_LINK;
        use super::super::super::kind::KIND_USER_LIST_ID;

        const FIELD: &str = "\u{1f}";
        const ENTRY: &str = "\u{1e}";
        const MAX_TEXT_BYTES: usize = 65536;
        const EARTH_RADIUS_METRES: f64 = 6_371_000.0;
        const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
        const PARTS: [&str; 5] = ["morning", "lunch", "tea", "evening", "night"];
        const WRITE_FAILED: &str = "the visit could not be written as text";
        const TRIGGER: &str = "Clock in";
        const CODE_START: &str = "To clock in, write ";
        const CODE_END: &str = " on a piece of paper, hold it in front of the service user's front door and send a photo of both.";
        const SYSTEM: &str = "You record a care worker's arrival at a service user's home for one visit. You are given the visit, the time now, how many minutes after the visit's start time it is, the code the worker must show, any photo the worker sent, the worker's earlier clock-ins at this service user, and the conversation so far. Apply these rules the same way every time. 1. The visit must be on today's day of the week; if it is not, refuse, and nothing is recorded. 2. If an earlier clock-in shows this worker already arrived for this visit today, refuse a second one. 3. The worker must be shown to be at the home by a photo sent with their latest message: a piece of paper with the code written on it, held in front of the front door of a home; a house number does not have to show. The paper must show exactly the code you are given, every digit, in the same order. The worker's word alone is never enough, and no position is used. When the latest message has no such photo, ask for it and nothing else; when a photo does not show the code on paper in front of a front door, say what is missing and ask for a new photo; when the worker answers twice without sending one, refuse and tell them to call the office, who will add the clock-in by hand. 4. When it is more than 15 minutes after the visit's start time, the worker must give the reason they are late: ask for it unless they already gave one, and do not clock them in until they give one; put their reason in late_reason. Early, or up to 15 minutes late, needs no question and late_reason is empty. Once a needed reason is given, being late is never a reason to refuse. When rules 1 to 3 are met and any reason needed under rule 4 has been given, call clock_in at once, with one line of notes about the service user and one line saying why you accepted. Nothing is recorded until you call clock_in. Answer in one or two short plain sentences. Name people by their names, never by ids.";

        pub async fn command(
            db_service: &(impl DbService + IdService),
            media_dir: &str,
            anthropic_url: &str,
            anthropic_api_key: &str,
            anthropic_model: &str,
            user_id: u64,
            post_id: u64,
            shift_id: u64,
            lat: f64,
            lon: f64,
            photo_asset_id: u64,
        ) -> Result<(), &'static str> {
            if anthropic_api_key.is_empty() {
                return Err("ANTHROPIC_API_KEY is not set");
            }
            let caller = match db_service.id::<UserListId>(user_id).await? {
                Some(caller) if caller.kind == u16::from(KIND_USER_LIST_ID) => caller,
                _ => return Err("the caller has no id record"),
            };
            let shift = match db_service.id::<CareListShift>(shift_id).await? {
                Some(shift) if shift.kind == u16::from(KIND_CARE_LIST_SHIFT) && (shift.staff_id == user_id || caller.user_type == UserListId::USER_TYPE_MANAGEMENT) => shift,
                _ => return Err("no shift of this carer"),
            };
            let slot = match db_service.id::<CareListSlot>(shift.slot_id).await? {
                Some(slot) if slot.kind == u16::from(KIND_CARE_LIST_SLOT) => slot,
                _ => return Err("the shift's visit is not a slot"),
            };
            let client_id = slot.user_id;
            let text_of = |bytes: &[u8]| String::from_utf8_lossy(&bytes[..bytes.iter().take_while(|byte| **byte != 0).count()]).into_owned();
            fn line(document: &str, index: usize) -> Result<&str, &'static str> {
                document.split('\n').nth(index).map(str::trim).ok_or("a person document has fewer than 16 lines")
            }
            fn name_of(document: &str) -> Result<String, &'static str> {
                let known_as = match line(document, 3)? {
                    "" => "",
                    _ => ", known as ",
                };
                Ok([line(document, 0)?, " ", line(document, 2)?, known_as, line(document, 3)?].concat())
            }
            let mut documents = Vec::new();
            for (person_id, no_id, no_document) in [
                (client_id, "the visit's service user has no id record", "the visit's service user has no person document"),
                (user_id, "the care worker has no id record", "the care worker has no person document"),
            ] {
                let person = match db_service.id::<UserListId>(person_id).await? {
                    Some(person) if person.kind == u16::from(KIND_USER_LIST_ID) => person,
                    _ => return Err(no_id),
                };
                if person.asset_id == 0 {
                    return Err(no_document);
                }
                let file = match db_service.id::<AssetListFile>(person.asset_id).await? {
                    Some(file) if file.kind == u16::from(KIND_ASSET_LIST_FILE) && file.asset_type == AssetListFile::ASSET_TYPE_TEXT => file,
                    _ => return Err("a person document is not a text file"),
                };
                let mut file_name_bytes = [0u8; 24];
                let file_name = file.file_name(&mut file_name_bytes)?;
                let document = tokio::fs::read_to_string(std::path::Path::new(media_dir).join(file_name)).await.map_err(|error| {
                    tracing::Span::current().record("message", tracing::field::display(&error));
                    "failed to read a person document"
                })?;
                if document.len() > MAX_TEXT_BYTES {
                    return Err("a person document is longer than 65,536 bytes");
                }
                documents.push(document);
            }
            let client_name = name_of(&documents[0])?;
            let carer_name = name_of(&documents[1])?;
            let address = [line(&documents[0], 9)?, line(&documents[0], 10)?, line(&documents[0], 11)?, line(&documents[0], 13)?].into_iter().filter(|part| !part.is_empty()).collect::<Vec<&str>>().join(", ");
            let postcode = line(&documents[0], 13)?;
            let mut found_geos: [std::mem::MaybeUninit<GeoListGeo>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let geo_count = db_service.filter1000(KIND_GEO_LIST_GEO, |geo: &GeoListGeo| text_of(&geo.postcode).chars().filter(|character| !character.is_whitespace()).eq(postcode.chars().filter(|character| !character.is_whitespace())), &mut found_geos).await?;
            let geo = (geo_count > 0).then(|| unsafe { found_geos[0].assume_init() });
            let sent = lat != 0.0 || lon != 0.0;
            let valid = sent && (-90.0..=90.0).contains(&lat) && (-180.0..=180.0).contains(&lon);
            let distance_metres = match (valid, geo) {
                (true, Some(geo)) => {
                    let d_lat = (geo.lat - lat).to_radians();
                    let d_lon = (geo.long - lon).to_radians();
                    let a = (d_lat / 2.0).sin().powi(2) + lat.to_radians().cos() * geo.lat.to_radians().cos() * (d_lon / 2.0).sin().powi(2);
                    Some((2.0 * EARTH_RADIUS_METRES * a.sqrt().asin()).round() as u64)
                }
                _ => None,
            };
            let mut found_links: [std::mem::MaybeUninit<GraphListLink>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let link_count = db_service.filter1000(KIND_GRAPH_LIST_LINK, |link: &GraphListLink| link.b_id == client_id && link.link_type == GraphListLink::LINK_TYPE_ASSET_TYPE_TEXT_CLOCK_IN, &mut found_links).await?;
            let mut log = None;
            for link in &found_links[..link_count] {
                match db_service.id::<AssetListFile>(unsafe { link.assume_init_ref() }.a_id).await? {
                    Some(file) if file.kind == u16::from(KIND_ASSET_LIST_FILE) && file.user_id == user_id => log = Some(file),
                    Some(_) => {}
                    None => return Err("a clock-in link points at no file"),
                }
            }
            let earlier = match log {
                Some(log) => {
                    let mut file_name_bytes = [0u8; 24];
                    let file_name = log.file_name(&mut file_name_bytes)?;
                    let earlier = tokio::fs::read_to_string(std::path::Path::new(media_dir).join(file_name)).await.map_err(|error| {
                        tracing::Span::current().record("message", tracing::field::display(&error));
                        "failed to read the clock-in file"
                    })?;
                    if earlier.len() > MAX_TEXT_BYTES {
                        return Err("the clock-in file is longer than 65,536 bytes");
                    }
                    Some(earlier)
                }
                None => None,
            };
            let mut found_bot_links: [std::mem::MaybeUninit<GraphListLink>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let bot_link_count = db_service.filter1000(KIND_GRAPH_LIST_LINK, |link: &GraphListLink| link.link_type == GraphListLink::LINK_TYPE_USER_TYPE_CLOCK_IN, &mut found_bot_links).await?;
            let bot_link = match bot_link_count {
                1 => unsafe { found_bot_links[0].assume_init() },
                0 => return Err("no bot user is linked as the clock-in"),
                _ => return Err("more than one bot user is linked as the clock-in"),
            };
            let bot = match db_service.id::<UserListId>(bot_link.a_id).await? {
                Some(bot) if bot.kind == u16::from(KIND_USER_LIST_ID) && bot.user_type == UserListId::USER_TYPE_BOT => bot,
                _ => return Err("the clock-in link points at no bot user"),
            };
            const NO_PHOTO_REACTION_OR_QUOTE: &str = "\u{1f}0\u{1f}0\u{1f}0\u{1f}0\u{1f}0\u{1f}0\u{1f}0\u{1f}0\u{1f}0\u{1f}0\u{1f}\u{1f}0\u{1e}";
            let trigger = [TRIGGER, " ", client_id.to_string().as_str(), " - "].concat();
            let post = match db_service.id::<ChatListPost>(post_id).await? {
                Some(post) if post.kind == u16::from(KIND_CHAT_LIST_POST) && post.user_id == user_id => post,
                _ => return Err("no chat of this user"),
            };
            let mut found_post_links: [std::mem::MaybeUninit<GraphListLink>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let post_link_count = db_service.filter1000(KIND_GRAPH_LIST_LINK, |link: &GraphListLink| link.a_id == post.id, &mut found_post_links).await?;
            if post_link_count == 1000 {
                return Err("a read of 1,000 links is cut short");
            }
            let post_links = unsafe { std::slice::from_raw_parts(found_post_links.as_ptr() as *const GraphListLink, post_link_count) };
            if !(post_links.iter().any(|link| link.link_type == GraphListLink::LINK_TYPE_CHAT_POST_SHIFT && link.b_id == shift.id) && post_links.iter().any(|link| link.link_type == GraphListLink::LINK_TYPE_CHAT_LIST_POST_RECIPIENT && link.b_id == bot.id)) {
                return Err("the chat is not this shift's clock-in chat");
            }
            let mut found_replies: [std::mem::MaybeUninit<ChatListReply>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let reply_count = db_service.filter1000(KIND_CHAT_LIST_REPLY, |reply: &ChatListReply| reply.post_id == post.id, &mut found_replies).await?;
            let replies = unsafe { std::slice::from_raw_parts(found_replies.as_ptr() as *const ChatListReply, reply_count) };
            let mut bot_file = None;
            let mut comments = Vec::new();
            for reply in replies.iter().filter(|reply| reply.user_id == user_id || reply.user_id == bot.id) {
                let file = match db_service.id::<AssetListFile>(reply.asset_id).await? {
                    Some(file) if file.kind == u16::from(KIND_ASSET_LIST_FILE) && file.asset_type == AssetListFile::ASSET_TYPE_TEXT && file.user_id == reply.user_id => file,
                    _ => return Err("a reply of the chat is not its writer's text file"),
                };
                let mut file_name_bytes = [0u8; 24];
                let file_name = file.file_name(&mut file_name_bytes)?;
                let said = tokio::fs::read_to_string(std::path::Path::new(media_dir).join(file_name)).await.map_err(|error| {
                    tracing::Span::current().record("message", tracing::field::display(&error));
                    "failed to read a reply of the chat"
                })?;
                let body = match (said.is_empty(), said.strip_suffix(ENTRY)) {
                    (true, _) => "",
                    (false, Some(body)) => body,
                    (false, None) => return Err("a reply of the chat does not end with U+001E"),
                };
                let speaker = match reply.user_id == bot.id {
                    true => "Assistant",
                    false => "Carer",
                };
                for comment in body.split(ENTRY).filter(|comment| !comment.is_empty()) {
                    if comment.split(FIELD).count() != 14 {
                        return Err("a comment of the chat is not 14 fields");
                    }
                    let mut fields = comment.split(FIELD);
                    let time = fields.next().ok_or("a comment of the chat has no time")?.parse::<i64>().map_err(|_| "a comment's time in the chat is not a number")?;
                    let text = fields.next().ok_or("a comment of the chat has no text")?;
                    if !(reply.user_id == bot.id && text.starts_with(&trigger)) {
                        comments.push((time, speaker, text.to_string()));
                    }
                }
                if reply.user_id == bot.id {
                    bot_file = Some(file);
                }
            }
            comments.sort_by_key(|(time, _, _)| *time);
            let given = match comments.iter().find_map(|(_, speaker, said)| match *speaker {
                "Assistant" => said.strip_prefix(CODE_START),
                _ => None,
            }) {
                Some(rest) => match rest.as_bytes().get(..6) {
                    Some(&[a, b, c, d, e, f]) => Some([a, b, c, d, e, f]),
                    _ => return Err("the chat's clock-in code is not six characters"),
                },
                None => None,
            };
            let number = std::hash::BuildHasher::hash_one(&std::collections::hash_map::RandomState::new(), chrono::Utc::now().timestamp_nanos_opt()) % 1_000_000;
            let digits: [u8; 6] = match given {
                Some(digits) => digits,
                None => std::array::from_fn(|place| b'0' + (number / 10u64.pow(5 - place as u32) % 10) as u8),
            };
            let code = std::str::from_utf8(&digits).map_err(|_| "the clock-in code is not text")?;
            let conversation = comments.iter().map(|(_, speaker, said)| [speaker, ": ", said.as_str()].concat()).collect::<Vec<String>>().join("\n");
            if conversation.len() > MAX_TEXT_BYTES {
                return Err("the chat's conversation is longer than 65,536 bytes");
            }
            let image = match photo_asset_id {
                0 => None,
                _ => {
                    let file = match db_service.id::<AssetListFile>(photo_asset_id).await? {
                        Some(file) if file.kind == u16::from(KIND_ASSET_LIST_FILE) && file.asset_type == AssetListFile::ASSET_TYPE_IMAGE && file.user_id == user_id => file,
                        _ => return Err("no photo of this user"),
                    };
                    let mut file_name_bytes = [0u8; 24];
                    let file_name = file.file_name(&mut file_name_bytes)?;
                    let bytes = tokio::fs::read(std::path::Path::new(media_dir).join(file_name)).await.map_err(|error| {
                        tracing::Span::current().record("message", tracing::field::display(&error));
                        "failed to read the photo"
                    })?;
                    let media_type = match file.mime {
                        AssetListFile::MIME_IMAGE_PNG => "image/png",
                        AssetListFile::MIME_IMAGE_JPG => "image/jpeg",
                        _ => return Err("the photo is neither a png nor a jpg"),
                    };
                    Some(serde_json::json!({ "type": "image", "source": { "type": "base64", "media_type": media_type, "data": base64::Engine::encode(&base64::engine::general_purpose::STANDARD, bytes) } }))
                }
            };
            if geo_count == 1000 || link_count == 1000 || reply_count == 1000 {
                return Err("a read of 1,000 records is cut short");
            }

            let now = chrono::Utc::now();
            let mut text = String::new();
            write!(
                text,
                "Service user: {}.\nCare worker: {}.\nVisit: {} {} visit, {:02}:{:02} to {:02}:{:02}, planned to start between {:02}:{:02} and {:02}:{:02}, {} minutes long. Every time here is UTC.\nTime now: {}.\n",
                client_name,
                carer_name,
                DAYS[usize::from(slot.availability / 5)],
                PARTS[usize::from(slot.availability % 5)],
                shift.start_time / 3600,
                shift.start_time % 3600 / 60,
                shift.end_time / 3600,
                shift.end_time % 3600 / 60,
                slot.earliest_start / 60,
                slot.earliest_start % 60,
                slot.latest_start / 60,
                slot.latest_start % 60,
                slot.duration_mins,
                now.format("%A %Y-%m-%d %H:%M UTC"),
            )
            .map_err(|_| WRITE_FAILED)?;
            let minutes_late = (now.timestamp().rem_euclid(86_400) - i64::from(shift.start_time)).max(0) / 60;
            write!(text, "It is {} minutes after the visit's start time.\n", minutes_late).map_err(|_| WRITE_FAILED)?;
            write!(text, "The service user's address is {}.\n", address).map_err(|_| WRITE_FAILED)?;
            write!(text, "The code the care worker must show on paper: {}.\n", code).map_err(|_| WRITE_FAILED)?;
            match photo_asset_id {
                0 => text.push_str("No photo was sent with the latest message.\n"),
                _ => text.push_str("The care worker sent the photo attached with the latest message.\n"),
            }
            text.push_str("\nEarlier clock-ins of this care worker at this service user, oldest first, one per line, fields separated by |:\n");
            match earlier {
                Some(earlier) => {
                    for entry in earlier.split(ENTRY).filter(|entry| !entry.is_empty()) {
                        write!(text, "{}\n", entry.replace(FIELD, " | ")).map_err(|_| WRITE_FAILED)?;
                    }
                }
                None => text.push_str("none\n"),
            }
            match conversation.is_empty() {
                false => write!(text, "\nThe conversation so far, oldest line first. Answer its last Carer line.\n{}", conversation).map_err(|_| WRITE_FAILED)?,
                true => text.push_str("\nThe care worker has not said anything yet. Open the conversation."),
            }
            let tools = serde_json::json!([{
                "name": "clock_in",
                "description": "Record that the care worker has arrived and is clocked in. Call it once, only when you are satisfied.",
                "input_schema": {
                    "type": "object",
                    "properties": {
                        "client_notes": { "type": "string", "description": "One line about the service user on arrival." },
                        "clock_in_reason": { "type": "string", "description": "One line saying why you accepted this clock-in." },
                        "late_reason": { "type": "string", "description": "When more than 15 minutes late: the care worker's reason in their words. Empty otherwise." },
                    },
                    "required": ["client_notes", "clock_in_reason", "late_reason"],
                },
            }]);
            let mut content = vec![serde_json::json!({ "type": "text", "text": text })];
            content.extend(image);
            let timestamp = now.timestamp_millis().to_string();
            let lat_text = match sent {
                true => lat.to_string(),
                false => String::new(),
            };
            let lon_text = match sent {
                true => lon.to_string(),
                false => String::new(),
            };
            let distance = match distance_metres {
                Some(metres) => metres.to_string(),
                None => String::new(),
            };
            let photo = match photo_asset_id {
                0 => String::new(),
                _ => photo_asset_id.to_string(),
            };
            let late_minutes = minutes_late.to_string();
            let arrival = [timestamp.as_str(), lat_text.as_str(), lon_text.as_str(), distance.as_str(), photo.as_str(), late_minutes.as_str()];
            let answer = match given {
                None => None,
                Some(_) => Some(super::ai_loop::command(
                anthropic_url,
                anthropic_api_key,
                anthropic_model,
                SYSTEM,
                &tools,
                vec![serde_json::json!({ "role": "user", "content": content })],
                String::new(),
                |entry: String, name: String, input: serde_json::Value| async move {
                    let called = match name.as_str() {
                        "clock_in" => match (input["client_notes"].as_str(), input["clock_in_reason"].as_str(), input["late_reason"].as_str()) {
                            _ if !entry.is_empty() => Err("already clocked in"),
                            (Some(_), Some(_), Some("")) if minutes_late > 15 => Err("more than 15 minutes late: clock_in needs the care worker's reason in late_reason"),
                            (Some(client_notes), Some(clock_in_reason), Some(late_reason)) => {
                                async {
                                    let fields = [arrival[0], arrival[1], arrival[2], arrival[3], arrival[4], client_notes, clock_in_reason, arrival[5], late_reason];
                                    if fields.iter().any(|field| field.contains(FIELD) || field.contains(ENTRY) || field.contains('\0')) {
                                        return Err("a field holds a delimiter or a zero byte");
                                    }
                                    let mut line = fields.join(FIELD);
                                    line.push_str(ENTRY);
                                    match log {
                                        Some(log) => {
                                            let mut file_name_bytes = [0u8; 24];
                                            let file_name = log.file_name(&mut file_name_bytes)?;
                                            let mut handle = tokio::fs::OpenOptions::new().append(true).open(std::path::Path::new(media_dir).join(file_name)).await.map_err(|error| {
                                                tracing::Span::current().record("message", tracing::field::display(&error));
                                                "the clock-in file could not be opened"
                                            })?;
                                            tokio::io::AsyncWriteExt::write_all(&mut handle, line.as_bytes()).await.map_err(|error| {
                                                tracing::Span::current().record("message", tracing::field::display(&error));
                                                "the clock-in file could not be written"
                                            })?;
                                        }
                                        None => {
                                            let file = AssetListFile::handle_post_list_file(db_service, media_dir, user_id, AssetListFile::ASSET_TYPE_TEXT, AssetListFile::MIME_TEXT_PLAIN, line.as_bytes()).await?;
                                            let next_id = db_service.next_id().await;
                                            let mut link: GraphListLink = unsafe { std::mem::zeroed() };
                                            link.id = next_id.id();
                                            link.kind = u16::from(KIND_GRAPH_LIST_LINK);
                                            link.a_id = file.id;
                                            link.b_id = client_id;
                                            link.link_type = GraphListLink::LINK_TYPE_ASSET_TYPE_TEXT_CLOCK_IN;
                                            db_service.create_with_id(unsafe { std::slice::from_raw_parts((&link as *const GraphListLink) as *const u8, std::mem::size_of::<GraphListLink>()) }).await?;
                                            next_id.commit();
                                        }
                                    }
                                    Ok(line)
                                }
                                .await
                            }
                            _ => Err("clock_in takes client_notes, clock_in_reason and late_reason"),
                        },
                        _ => Err("no such tool"),
                    };
                    match called {
                        Ok(line) => (line, Ok(String::from("clocked in"))),
                        Err(error) => (entry, Err(error)),
                    }
                },
            )
            .await?
            .1),
            };
            let said = match &answer {
                Some(answer) => [answer.as_str(), "", ""],
                None => [CODE_START, code, CODE_END],
            };
            if said.iter().any(|part| part.contains(FIELD) || part.contains(ENTRY) || part.contains('\0')) {
                return Err("the answer holds a delimiter of the chat or a zero byte");
            }
            let comment = [chrono::Utc::now().timestamp_millis().to_string().as_str(), FIELD, said[0], said[1], said[2], NO_PHOTO_REACTION_OR_QUOTE].concat();
            match bot_file {
                Some(bot_file) => {
                    let mut file_name_bytes = [0u8; 24];
                    let file_name = bot_file.file_name(&mut file_name_bytes)?;
                    let mut handle = tokio::fs::OpenOptions::new().append(true).open(std::path::Path::new(media_dir).join(file_name)).await.map_err(|error| {
                        tracing::Span::current().record("message", tracing::field::display(&error));
                        "the bot's reply file could not be opened"
                    })?;
                    tokio::io::AsyncWriteExt::write_all(&mut handle, comment.as_bytes()).await.map_err(|error| {
                        tracing::Span::current().record("message", tracing::field::display(&error));
                        "the bot's reply file could not be written"
                    })?;
                }
                None => {
                    let file = AssetListFile::handle_post_list_file(db_service, media_dir, bot.id, AssetListFile::ASSET_TYPE_TEXT, AssetListFile::MIME_TEXT_PLAIN, comment.as_bytes()).await?;
                    let mut reply: ChatListReply = unsafe { std::mem::zeroed() };
                    reply.post_id = post.id;
                    reply.user_id = bot.id;
                    reply.asset_id = file.id;
                    ChatListReply::handle_post_list_reply(db_service, bot.id, UserListId::USER_TYPE_BOT, reply).await?;
                }
            }
            Ok(())
        }
    }

    pub mod ai_clock_out {
        use std::fmt::Write;

        use super::super::asset::AssetListFile;
        use super::super::care::CareListShift;
        use super::super::care::CareListSlot;
        use super::super::chat::ChatListPost;
        use super::super::chat::ChatListReply;
        use super::super::db_service::DbService;
        use super::super::geo::GeoListGeo;
        use super::super::graph::GraphListLink;
        use super::super::id_service::IdService;
        use super::super::user::UserListId;
        use super::super::super::kind::KIND_ASSET_LIST_FILE;
        use super::super::super::kind::KIND_CARE_LIST_SHIFT;
        use super::super::super::kind::KIND_CARE_LIST_SLOT;
        use super::super::super::kind::KIND_CHAT_LIST_POST;
        use super::super::super::kind::KIND_CHAT_LIST_REPLY;
        use super::super::super::kind::KIND_GEO_LIST_GEO;
        use super::super::super::kind::KIND_GRAPH_LIST_LINK;
        use super::super::super::kind::KIND_USER_LIST_ID;

        const FIELD: &str = "\u{1f}";
        const ENTRY: &str = "\u{1e}";
        const MAX_TEXT_BYTES: usize = 65536;
        const EARTH_RADIUS_METRES: f64 = 6_371_000.0;
        const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
        const PARTS: [&str; 5] = ["morning", "lunch", "tea", "evening", "night"];
        const WRITE_FAILED: &str = "the visit could not be written as text";
        const TRIGGER: &str = "Clock out";
        const NOT_CLOCKED_IN: &str = "You haven't clocked in for this visit yet, so I can't clock you out.";
        const SYSTEM: &str = "You close a care worker's visit to a service user. You are given the visit, the time, how many minutes before or after the visit's end time it is, the phone's position and its distance from the service user's address when known, any photo the worker sent, the service user's care plan, the worker's earlier clock-outs at this service user, and the conversation so far. The care plan holds everything needed to care for the service user: what is due at this visit, the tasks, the medicines with their doses and times, and the service user's needs and risks; take all of it from the care plan. Hold a short, natural conversation with the worker. Ask whatever you need, in whatever order suits the conversation, and combine questions where that is natural. By the end you must know: 1. for every task the care plan says is due at this visit, by name, whether it was completed, partly completed, refused, not required or not completed, with the reason whenever it was partly completed, refused or not completed (the reason is why it happened, such as what the service user said; 'he refused', 'her choice' and 'she didn't want it' only say that it was refused and are not reasons, so ask why when the worker has not said), and anything the worker noticed while doing it; a blanket answer such as 'did everything' or 'all done' that does not name the tasks confirms none of them; 2. for every medicine the care plan says is due at this visit, by the name and dose the care plan gives, whether it was given, prompted, refused, or not given because the service user was asleep, away or it was not available, with the reason; 3. whether the worker noticed any marks, bruises, wounds or sore skin, and for each one where it is, what it looks like and who it was reported to; 4. what the service user ate and drank; 5. how the service user was; 6. anything that happened, such as a fall or an injury, and who it was reported to, never something already recorded under a task or a medicine; 7. how the home was left; 8. when it is more than 15 minutes before or after the visit's end time, why the worker is leaving early or late, in their words: ask for it unless they already said, and never refuse because of the time. Keep it short: never ask for what the worker has already told you, never ask how or where a task was done, and ask a follow-up question only when an answer is missing or unclear, or when something went wrong, and about the same thing at most once: when the worker's second answer is still not specific, record what they said. Never record anything the worker did not tell you. Nothing is recorded until you call clock_out; call it once, when you know all eight. Every message you send is at most two short plain sentences: never list every task in one message; ask about a few at a time. Name people by their names, never by ids.";
        const TASK_SLOTS: usize = 50;
        const MEDICATION_SLOTS: usize = 50;
        const MARK_SLOTS: usize = 10;
        const TASK_OUTCOMES: [&str; 5] = ["completed", "partly completed", "refused", "not required", "not completed"];
        const MEDICATION_OUTCOMES: [&str; 6] = ["given", "prompted", "refused", "asleep", "away", "not available"];

        pub async fn command(
            db_service: &(impl DbService + IdService),
            media_dir: &str,
            anthropic_url: &str,
            anthropic_api_key: &str,
            anthropic_model: &str,
            user_id: u64,
            post_id: u64,
            shift_id: u64,
            lat: f64,
            lon: f64,
            photo_asset_id: u64,
        ) -> Result<(), &'static str> {
            if anthropic_api_key.is_empty() {
                return Err("ANTHROPIC_API_KEY is not set");
            }
            let caller = match db_service.id::<UserListId>(user_id).await? {
                Some(caller) if caller.kind == u16::from(KIND_USER_LIST_ID) => caller,
                _ => return Err("the caller has no id record"),
            };
            let shift = match db_service.id::<CareListShift>(shift_id).await? {
                Some(shift) if shift.kind == u16::from(KIND_CARE_LIST_SHIFT) && (shift.staff_id == user_id || caller.user_type == UserListId::USER_TYPE_MANAGEMENT) => shift,
                _ => return Err("no shift of this carer"),
            };
            let slot = match db_service.id::<CareListSlot>(shift.slot_id).await? {
                Some(slot) if slot.kind == u16::from(KIND_CARE_LIST_SLOT) => slot,
                _ => return Err("the shift's visit is not a slot"),
            };
            let client_id = slot.user_id;
            let text_of = |bytes: &[u8]| String::from_utf8_lossy(&bytes[..bytes.iter().take_while(|byte| **byte != 0).count()]).into_owned();
            fn line(document: &str, index: usize) -> Result<&str, &'static str> {
                document.split('\n').nth(index).map(str::trim).ok_or("a person document has fewer than 16 lines")
            }
            fn name_of(document: &str) -> Result<String, &'static str> {
                let known_as = match line(document, 3)? {
                    "" => "",
                    _ => ", known as ",
                };
                Ok([line(document, 0)?, " ", line(document, 2)?, known_as, line(document, 3)?].concat())
            }
            let mut documents = Vec::new();
            for (person_id, no_id, no_document) in [
                (client_id, "the visit's service user has no id record", "the visit's service user has no person document"),
                (user_id, "the care worker has no id record", "the care worker has no person document"),
            ] {
                let person = match db_service.id::<UserListId>(person_id).await? {
                    Some(person) if person.kind == u16::from(KIND_USER_LIST_ID) => person,
                    _ => return Err(no_id),
                };
                if person.asset_id == 0 {
                    return Err(no_document);
                }
                let file = match db_service.id::<AssetListFile>(person.asset_id).await? {
                    Some(file) if file.kind == u16::from(KIND_ASSET_LIST_FILE) && file.asset_type == AssetListFile::ASSET_TYPE_TEXT => file,
                    _ => return Err("a person document is not a text file"),
                };
                let mut file_name_bytes = [0u8; 24];
                let file_name = file.file_name(&mut file_name_bytes)?;
                let document = tokio::fs::read_to_string(std::path::Path::new(media_dir).join(file_name)).await.map_err(|error| {
                    tracing::Span::current().record("message", tracing::field::display(&error));
                    "failed to read a person document"
                })?;
                if document.len() > MAX_TEXT_BYTES {
                    return Err("a person document is longer than 65,536 bytes");
                }
                documents.push(document);
            }
            let client_name = name_of(&documents[0])?;
            let carer_name = name_of(&documents[1])?;
            let address = [line(&documents[0], 9)?, line(&documents[0], 10)?, line(&documents[0], 11)?, line(&documents[0], 13)?].into_iter().filter(|part| !part.is_empty()).collect::<Vec<&str>>().join(", ");
            let postcode = line(&documents[0], 13)?;
            let mut found_geos: [std::mem::MaybeUninit<GeoListGeo>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let geo_count = db_service.filter1000(KIND_GEO_LIST_GEO, |geo: &GeoListGeo| text_of(&geo.postcode).chars().filter(|character| !character.is_whitespace()).eq(postcode.chars().filter(|character| !character.is_whitespace())), &mut found_geos).await?;
            let geo = (geo_count > 0).then(|| unsafe { found_geos[0].assume_init() });
            let sent = lat != 0.0 || lon != 0.0;
            let valid = sent && (-90.0..=90.0).contains(&lat) && (-180.0..=180.0).contains(&lon);
            let distance_metres = match (valid, geo) {
                (true, Some(geo)) => {
                    let d_lat = (geo.lat - lat).to_radians();
                    let d_lon = (geo.long - lon).to_radians();
                    let a = (d_lat / 2.0).sin().powi(2) + lat.to_radians().cos() * geo.lat.to_radians().cos() * (d_lon / 2.0).sin().powi(2);
                    Some((2.0 * EARTH_RADIUS_METRES * a.sqrt().asin()).round() as u64)
                }
                _ => None,
            };
            let mut found_links: [std::mem::MaybeUninit<GraphListLink>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let plan_count = db_service.filter1000(KIND_GRAPH_LIST_LINK, |link: &GraphListLink| link.b_id == client_id && link.link_type == GraphListLink::LINK_TYPE_ASSET_TYPE_TEXT_CARE_PLAN, &mut found_links).await?;
            let plan = match plan_count {
                0 => None,
                _ => {
                    let file = match db_service.id::<AssetListFile>(unsafe { found_links[0].assume_init_ref() }.a_id).await? {
                        Some(file) if file.kind == u16::from(KIND_ASSET_LIST_FILE) && file.asset_type == AssetListFile::ASSET_TYPE_TEXT => file,
                        _ => return Err("the care plan is not a text file"),
                    };
                    let mut file_name_bytes = [0u8; 24];
                    let file_name = file.file_name(&mut file_name_bytes)?;
                    let plan = tokio::fs::read_to_string(std::path::Path::new(media_dir).join(file_name)).await.map_err(|error| {
                        tracing::Span::current().record("message", tracing::field::display(&error));
                        "failed to read the care plan"
                    })?;
                    if plan.len() > MAX_TEXT_BYTES {
                        return Err("the care plan is longer than 65,536 bytes");
                    }
                    Some(plan)
                }
            };
            let link_count = db_service.filter1000(KIND_GRAPH_LIST_LINK, |link: &GraphListLink| link.b_id == client_id && link.link_type == GraphListLink::LINK_TYPE_ASSET_TYPE_TEXT_CLOCK_OUT, &mut found_links).await?;
            let mut log = None;
            for link in &found_links[..link_count] {
                match db_service.id::<AssetListFile>(unsafe { link.assume_init_ref() }.a_id).await? {
                    Some(file) if file.kind == u16::from(KIND_ASSET_LIST_FILE) && file.user_id == user_id => log = Some(file),
                    Some(_) => {}
                    None => return Err("a clock-out link points at no file"),
                }
            }
            let earlier = match log {
                Some(log) => {
                    let mut file_name_bytes = [0u8; 24];
                    let file_name = log.file_name(&mut file_name_bytes)?;
                    let earlier = tokio::fs::read_to_string(std::path::Path::new(media_dir).join(file_name)).await.map_err(|error| {
                        tracing::Span::current().record("message", tracing::field::display(&error));
                        "failed to read the clock-out file"
                    })?;
                    if earlier.len() > MAX_TEXT_BYTES {
                        return Err("the clock-out file is longer than 65,536 bytes");
                    }
                    Some(earlier)
                }
                None => None,
            };
            let clock_in_count = db_service.filter1000(KIND_GRAPH_LIST_LINK, |link: &GraphListLink| link.b_id == client_id && link.link_type == GraphListLink::LINK_TYPE_ASSET_TYPE_TEXT_CLOCK_IN, &mut found_links).await?;
            let mut clock_in_file = None;
            for link in &found_links[..clock_in_count] {
                match db_service.id::<AssetListFile>(unsafe { link.assume_init_ref() }.a_id).await? {
                    Some(file) if file.kind == u16::from(KIND_ASSET_LIST_FILE) && file.user_id == user_id => clock_in_file = Some(file),
                    Some(_) => {}
                    None => return Err("a clock-in link points at no file"),
                }
            }
            let clock_ins = match clock_in_file {
                Some(clock_in_file) => {
                    let mut file_name_bytes = [0u8; 24];
                    let file_name = clock_in_file.file_name(&mut file_name_bytes)?;
                    let clock_ins = tokio::fs::read_to_string(std::path::Path::new(media_dir).join(file_name)).await.map_err(|error| {
                        tracing::Span::current().record("message", tracing::field::display(&error));
                        "failed to read the clock-in file"
                    })?;
                    if clock_ins.len() > MAX_TEXT_BYTES {
                        return Err("the clock-in file is longer than 65,536 bytes");
                    }
                    Some(clock_ins)
                }
                None => None,
            };
            let last_timestamp = |entries: &str, missing: &'static str, unreadable: &'static str| -> Result<i64, &'static str> {
                let entry = entries.split(ENTRY).filter(|entry| !entry.is_empty()).last().ok_or(missing)?;
                let timestamp = entry.split(FIELD).next().ok_or(missing)?;
                timestamp.parse::<i64>().map_err(|_| unreadable)
            };
            let last_clock_in = clock_ins.as_deref().map(|entries| last_timestamp(entries, "the clock-in file holds no entry", "the last clock-in's timestamp is not a number")).transpose()?;
            let last_clock_out = earlier.as_deref().map(|entries| last_timestamp(entries, "the clock-out file holds no entry", "the last clock-out's timestamp is not a number")).transpose()?;
            let clocked_in = last_clock_in.is_some_and(|last_clock_in| last_clock_out.is_none_or(|last_clock_out| last_clock_in > last_clock_out));
            let mut found_bot_links: [std::mem::MaybeUninit<GraphListLink>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let bot_link_count = db_service.filter1000(KIND_GRAPH_LIST_LINK, |link: &GraphListLink| link.link_type == GraphListLink::LINK_TYPE_USER_TYPE_CLOCK_OUT, &mut found_bot_links).await?;
            let bot_link = match bot_link_count {
                1 => unsafe { found_bot_links[0].assume_init() },
                0 => return Err("no bot user is linked as the clock-out"),
                _ => return Err("more than one bot user is linked as the clock-out"),
            };
            let bot = match db_service.id::<UserListId>(bot_link.a_id).await? {
                Some(bot) if bot.kind == u16::from(KIND_USER_LIST_ID) && bot.user_type == UserListId::USER_TYPE_BOT => bot,
                _ => return Err("the clock-out link points at no bot user"),
            };
            const NO_PHOTO_REACTION_OR_QUOTE: &str = "\u{1f}0\u{1f}0\u{1f}0\u{1f}0\u{1f}0\u{1f}0\u{1f}0\u{1f}0\u{1f}0\u{1f}0\u{1f}\u{1f}0\u{1e}";
            let trigger = [TRIGGER, " ", client_id.to_string().as_str(), " - "].concat();
            let post = match db_service.id::<ChatListPost>(post_id).await? {
                Some(post) if post.kind == u16::from(KIND_CHAT_LIST_POST) && post.user_id == user_id => post,
                _ => return Err("no chat of this user"),
            };
            let mut found_post_links: [std::mem::MaybeUninit<GraphListLink>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let post_link_count = db_service.filter1000(KIND_GRAPH_LIST_LINK, |link: &GraphListLink| link.a_id == post.id, &mut found_post_links).await?;
            if post_link_count == 1000 {
                return Err("a read of 1,000 links is cut short");
            }
            let post_links = unsafe { std::slice::from_raw_parts(found_post_links.as_ptr() as *const GraphListLink, post_link_count) };
            if !(post_links.iter().any(|link| link.link_type == GraphListLink::LINK_TYPE_CHAT_POST_SHIFT && link.b_id == shift.id) && post_links.iter().any(|link| link.link_type == GraphListLink::LINK_TYPE_CHAT_LIST_POST_RECIPIENT && link.b_id == bot.id)) {
                return Err("the chat is not this shift's clock-out chat");
            }
            let mut found_replies: [std::mem::MaybeUninit<ChatListReply>; 1000] = unsafe { std::mem::MaybeUninit::uninit().assume_init() };
            let reply_count = db_service.filter1000(KIND_CHAT_LIST_REPLY, |reply: &ChatListReply| reply.post_id == post.id, &mut found_replies).await?;
            let replies = unsafe { std::slice::from_raw_parts(found_replies.as_ptr() as *const ChatListReply, reply_count) };
            let mut bot_file = None;
            let mut comments = Vec::new();
            for reply in replies.iter().filter(|reply| reply.user_id == user_id || reply.user_id == bot.id) {
                let file = match db_service.id::<AssetListFile>(reply.asset_id).await? {
                    Some(file) if file.kind == u16::from(KIND_ASSET_LIST_FILE) && file.asset_type == AssetListFile::ASSET_TYPE_TEXT && file.user_id == reply.user_id => file,
                    _ => return Err("a reply of the chat is not its writer's text file"),
                };
                let mut file_name_bytes = [0u8; 24];
                let file_name = file.file_name(&mut file_name_bytes)?;
                let said = tokio::fs::read_to_string(std::path::Path::new(media_dir).join(file_name)).await.map_err(|error| {
                    tracing::Span::current().record("message", tracing::field::display(&error));
                    "failed to read a reply of the chat"
                })?;
                let body = match (said.is_empty(), said.strip_suffix(ENTRY)) {
                    (true, _) => "",
                    (false, Some(body)) => body,
                    (false, None) => return Err("a reply of the chat does not end with U+001E"),
                };
                let speaker = match reply.user_id == bot.id {
                    true => "Assistant",
                    false => "Carer",
                };
                for comment in body.split(ENTRY).filter(|comment| !comment.is_empty()) {
                    if comment.split(FIELD).count() != 14 {
                        return Err("a comment of the chat is not 14 fields");
                    }
                    let mut fields = comment.split(FIELD);
                    let time = fields.next().ok_or("a comment of the chat has no time")?.parse::<i64>().map_err(|_| "a comment's time in the chat is not a number")?;
                    let text = fields.next().ok_or("a comment of the chat has no text")?;
                    if !(reply.user_id == bot.id && text.starts_with(&trigger)) {
                        comments.push((time, speaker, text.to_string()));
                    }
                }
                if reply.user_id == bot.id {
                    bot_file = Some(file);
                }
            }
            comments.sort_by_key(|(time, _, _)| *time);
            let conversation = comments.iter().map(|(_, speaker, said)| [speaker, ": ", said.as_str()].concat()).collect::<Vec<String>>().join("\n");
            if conversation.len() > MAX_TEXT_BYTES {
                return Err("the chat's conversation is longer than 65,536 bytes");
            }
            let answer = match clocked_in {
                false => NOT_CLOCKED_IN.to_string(),
                true => {
                    let image = match photo_asset_id {
                        0 => None,
                        _ => {
                            let file = match db_service.id::<AssetListFile>(photo_asset_id).await? {
                                Some(file) if file.kind == u16::from(KIND_ASSET_LIST_FILE) && file.asset_type == AssetListFile::ASSET_TYPE_IMAGE && file.user_id == user_id => file,
                                _ => return Err("no photo of this user"),
                            };
                            let mut file_name_bytes = [0u8; 24];
                            let file_name = file.file_name(&mut file_name_bytes)?;
                            let bytes = tokio::fs::read(std::path::Path::new(media_dir).join(file_name)).await.map_err(|error| {
                                tracing::Span::current().record("message", tracing::field::display(&error));
                                "failed to read the photo"
                            })?;
                            let media_type = match file.mime {
                                AssetListFile::MIME_IMAGE_PNG => "image/png",
                                AssetListFile::MIME_IMAGE_JPG => "image/jpeg",
                                _ => return Err("the photo is neither a png nor a jpg"),
                            };
                            Some(serde_json::json!({ "type": "image", "source": { "type": "base64", "media_type": media_type, "data": base64::Engine::encode(&base64::engine::general_purpose::STANDARD, bytes) } }))
                        }
                    };
                    if geo_count == 1000 || plan_count == 1000 || link_count == 1000 || clock_in_count == 1000 || reply_count == 1000 {
                        return Err("a read of 1,000 records is cut short");
                    }

                    let now = chrono::Utc::now();
                    let mut text = String::new();
                    write!(
                        text,
                        "Service user: {}.\nCare worker: {}.\nVisit: {} {} visit, {:02}:{:02} to {:02}:{:02}, planned to start between {:02}:{:02} and {:02}:{:02}, {} minutes long. Every time here is UTC.\nTime now: {}.\n",
                        client_name,
                        carer_name,
                        DAYS[usize::from(slot.availability / 5)],
                        PARTS[usize::from(slot.availability % 5)],
                        shift.start_time / 3600,
                        shift.start_time % 3600 / 60,
                        shift.end_time / 3600,
                        shift.end_time % 3600 / 60,
                        slot.earliest_start / 60,
                        slot.earliest_start % 60,
                        slot.latest_start / 60,
                        slot.latest_start % 60,
                        slot.duration_mins,
                        now.format("%A %Y-%m-%d %H:%M UTC"),
                    )
                    .map_err(|_| WRITE_FAILED)?;
                    let minutes_from_end = ((now.timestamp() - i64::from(shift.end_time) + 43_200).rem_euclid(86_400) - 43_200) / 60;
                    match minutes_from_end < 0 {
                        true => write!(text, "It is {} minutes before the visit's end time.\n", -minutes_from_end).map_err(|_| WRITE_FAILED)?,
                        false => write!(text, "It is {} minutes after the visit's end time.\n", minutes_from_end).map_err(|_| WRITE_FAILED)?,
                    }
                    match (sent, valid) {
                        (false, _) => text.push_str("The care worker's phone sent no position.\n"),
                        (true, false) => write!(text, "The care worker's phone reports latitude {}, longitude {}, which is not a valid position.\n", lat, lon).map_err(|_| WRITE_FAILED)?,
                        (true, true) => write!(text, "The care worker's phone reports latitude {}, longitude {}.\n", lat, lon).map_err(|_| WRITE_FAILED)?,
                    }
                    match distance_metres {
                        Some(metres) => write!(text, "The service user's address is {}; the phone is {} metres from it.\n", address, metres).map_err(|_| WRITE_FAILED)?,
                        None => write!(text, "The service user's address is {}; the distance is not known.\n", address).map_err(|_| WRITE_FAILED)?,
                    }
                    match photo_asset_id {
                        0 => text.push_str("No photo was sent.\n"),
                        _ => text.push_str("The care worker sent the photo attached.\n"),
                    }
                    match plan {
                        Some(_) => text.push_str("The service user's care plan is the text before these facts.\n"),
                        None => text.push_str("Care plan: none on file.\n"),
                    }
                    text.push_str("\nEarlier clock-outs of this care worker at this service user, oldest first, one per line, fields separated by |:\n");
                    match earlier {
                        Some(earlier) => {
                            for entry in earlier.split(ENTRY).filter(|entry| !entry.is_empty()) {
                                write!(text, "{}\n", entry.replace(FIELD, " | ")).map_err(|_| WRITE_FAILED)?;
                            }
                        }
                        None => text.push_str("none\n"),
                    }
                    match conversation.is_empty() {
                        false => write!(text, "\nThe conversation so far, oldest line first. Answer its last Carer line.\n{}", conversation).map_err(|_| WRITE_FAILED)?,
                        true => text.push_str("\nThe care worker has not said anything yet. Open the conversation."),
                    }
                    let tools = serde_json::json!([{
                        "name": "clock_out",
                        "description": "Record that the visit is complete and the care worker is clocked out. Call it once, only when you know everything your instructions list.",
                        "input_schema": {
                            "type": "object",
                            "properties": {
                                "tasks": {
                                    "type": "array",
                                    "maxItems": TASK_SLOTS,
                                    "description": "Every task the care plan says is due at this visit, each confirmed by the worker by name.",
                                    "items": {
                                        "type": "object",
                                        "properties": {
                                            "name": { "type": "string", "description": "The task as the care plan names it." },
                                            "outcome": { "type": "string", "enum": TASK_OUTCOMES },
                                            "note": { "type": "string", "description": "What the worker noticed while doing it, or why it was not completed; empty when there is nothing." },
                                        },
                                        "required": ["name", "outcome", "note"],
                                    },
                                },
                                "medications": {
                                    "type": "array",
                                    "maxItems": MEDICATION_SLOTS,
                                    "description": "Each dose or medicine due at this visit, as the worker reported it.",
                                    "items": {
                                        "type": "object",
                                        "properties": {
                                            "name": { "type": "string", "description": "The dose or medicine, such as morning dosette or paracetamol." },
                                            "outcome": { "type": "string", "enum": MEDICATION_OUTCOMES },
                                            "note": { "type": "string", "description": "The reason when it was not given, or anything worth noting; empty when there is nothing." },
                                        },
                                        "required": ["name", "outcome", "note"],
                                    },
                                },
                                "marks_noticed": { "type": "string", "enum": ["yes", "no"], "description": "Whether the worker noticed any marks, bruises, wounds or sore skin." },
                                "marks": {
                                    "type": "array",
                                    "maxItems": MARK_SLOTS,
                                    "description": "Each mark the worker noticed; empty when marks_noticed is no.",
                                    "items": {
                                        "type": "object",
                                        "properties": {
                                            "where": { "type": "string", "description": "Where on the body." },
                                            "what": { "type": "string", "description": "What it looks like." },
                                            "reported_to": { "type": "string", "description": "Who it was reported to." },
                                        },
                                        "required": ["where", "what", "reported_to"],
                                    },
                                },
                                "food_and_drink": { "type": "string", "description": "What the service user ate and drank." },
                                "client_notes": { "type": "string", "description": "How the service user was during the visit." },
                                "incidents": { "type": "string", "description": "Anything that happened, such as a fall or an injury; empty when nothing happened." },
                                "incidents_reported_to": { "type": "string", "description": "Who each incident was reported to; empty when nothing happened." },
                                "home_left_safe": { "type": "string", "description": "How the home was left, such as the door locked and the key safe closed." },
                                "clock_out_reason": { "type": "string", "description": "One line saying why you are satisfied the visit is complete." },
                                "early_late_reason": { "type": "string", "description": "When it is more than 15 minutes before or after the visit's end time: the worker's reason for leaving early or late, in their words. Empty otherwise." },
                            },
                            "required": ["tasks", "medications", "marks_noticed", "marks", "food_and_drink", "client_notes", "incidents", "incidents_reported_to", "home_left_safe", "clock_out_reason", "early_late_reason"],
                        },
                    }]);
                    let mut content: Vec<serde_json::Value> = plan
                        .iter()
                        .map(|plan| {
                            let care_plan = ["Care plan:\n", plan.trim()].concat();
                            serde_json::json!({ "type": "text", "text": care_plan, "cache_control": { "type": "ephemeral" } })
                        })
                        .collect();
                    content.push(serde_json::json!({ "type": "text", "text": text }));
                    content.extend(image);
                    let timestamp = now.timestamp_millis().to_string();
                    let lat_text = match sent {
                        true => lat.to_string(),
                        false => String::new(),
                    };
                    let lon_text = match sent {
                        true => lon.to_string(),
                        false => String::new(),
                    };
                    let distance = match distance_metres {
                        Some(metres) => metres.to_string(),
                        None => String::new(),
                    };
                    let photo = match photo_asset_id {
                        0 => String::new(),
                        _ => photo_asset_id.to_string(),
                    };
                    let departure = [timestamp.as_str(), lat_text.as_str(), lon_text.as_str(), distance.as_str(), photo.as_str()];
                    let (_, answer) = super::ai_loop::command(
                        anthropic_url,
                        anthropic_api_key,
                        anthropic_model,
                        SYSTEM,
                        &tools,
                        vec![serde_json::json!({ "role": "user", "content": content })],
                        String::new(),
                        |entry: String, name: String, input: serde_json::Value| async move {
                            let called = match name.as_str() {
                                "clock_out" => match (
                                    input["tasks"].as_array(),
                                    input["medications"].as_array(),
                                    input["marks_noticed"].as_str(),
                                    input["marks"].as_array(),
                                    input["food_and_drink"].as_str(),
                                    input["client_notes"].as_str(),
                                    input["incidents"].as_str(),
                                    input["incidents_reported_to"].as_str(),
                                    input["home_left_safe"].as_str(),
                                    input["clock_out_reason"].as_str(),
                                    input["early_late_reason"].as_str(),
                                ) {
                                    _ if !entry.is_empty() => Err("already clocked out"),
                                    (Some(_), Some(_), Some(_), Some(_), Some(_), Some(_), Some(_), Some(_), Some(_), Some(_), Some("")) if minutes_from_end.abs() > 15 => Err("more than 15 minutes before or after the visit's end time: clock_out needs the care worker's reason in early_late_reason"),
                                    (Some(tasks), Some(medications), Some(marks_noticed), Some(marks), Some(food_and_drink), Some(client_notes), Some(incidents), Some(incidents_reported_to), Some(home_left_safe), Some(clock_out_reason), Some(early_late_reason)) => {
                                        async {
                                            if tasks.len() > TASK_SLOTS {
                                                return Err("more than 50 tasks");
                                            }
                                            if medications.len() > MEDICATION_SLOTS {
                                                return Err("more than 50 medications");
                                            }
                                            if marks.len() > MARK_SLOTS {
                                                return Err("more than 10 marks");
                                            }
                                            match (marks_noticed, marks.len()) {
                                                ("yes", 0) => return Err("marks_noticed is yes but no mark is given"),
                                                ("no", 0) | ("yes", _) => {}
                                                ("no", _) => return Err("marks_noticed is no but marks are given"),
                                                _ => return Err("marks_noticed is neither yes nor no"),
                                            }
                                            if tasks.iter().any(|task| !matches!(task["outcome"].as_str(), Some(outcome) if TASK_OUTCOMES.contains(&outcome))) {
                                                return Err("a task's outcome is not one of the task outcomes");
                                            }
                                            if medications.iter().any(|medication| !matches!(medication["outcome"].as_str(), Some(outcome) if MEDICATION_OUTCOMES.contains(&outcome))) {
                                                return Err("a medication's outcome is not one of the medication outcomes");
                                            }
                                            let slots = |items: &Vec<serde_json::Value>, keys: &[&str], count: usize, missing: &'static str| -> Result<Vec<String>, &'static str> {
                                                let filled = items
                                                    .iter()
                                                    .map(|item| keys.iter().map(|key| item[*key].as_str().map(str::to_string).ok_or(missing)).collect::<Result<Vec<String>, &'static str>>())
                                                    .collect::<Result<Vec<Vec<String>>, &'static str>>()?;
                                                Ok(filled.into_iter().flatten().chain(std::iter::repeat(String::new())).take(count * keys.len()).collect())
                                            };
                                            let task_fields = slots(tasks, &["name", "outcome", "note"], TASK_SLOTS, "a task needs a name, an outcome and a note")?;
                                            let medication_fields = slots(medications, &["name", "outcome", "note"], MEDICATION_SLOTS, "a medication needs a name, an outcome and a note")?;
                                            let mark_fields = slots(marks, &["where", "what", "reported_to"], MARK_SLOTS, "a mark needs where, what and reported_to")?;
                                            let fields: Vec<String> = departure
                                                .iter()
                                                .map(|field| field.to_string())
                                                .chain([food_and_drink, client_notes, incidents, incidents_reported_to, home_left_safe, clock_out_reason, marks_noticed].into_iter().map(str::to_string))
                                                .chain(task_fields)
                                                .chain(medication_fields)
                                                .chain(mark_fields)
                                                .chain([minutes_from_end.to_string(), early_late_reason.to_string()])
                                                .collect();
                                            if fields.iter().any(|field| field.contains(FIELD) || field.contains(ENTRY) || field.contains('\0')) {
                                                return Err("a field holds a delimiter or a zero byte");
                                            }
                                            let mut line = fields.join(FIELD);
                                            line.push_str(ENTRY);
                                            match log {
                                                Some(log) => {
                                                    let mut file_name_bytes = [0u8; 24];
                                                    let file_name = log.file_name(&mut file_name_bytes)?;
                                                    let mut handle = tokio::fs::OpenOptions::new().append(true).open(std::path::Path::new(media_dir).join(file_name)).await.map_err(|error| {
                                                        tracing::Span::current().record("message", tracing::field::display(&error));
                                                        "the clock-out file could not be opened"
                                                    })?;
                                                    tokio::io::AsyncWriteExt::write_all(&mut handle, line.as_bytes()).await.map_err(|error| {
                                                        tracing::Span::current().record("message", tracing::field::display(&error));
                                                        "the clock-out file could not be written"
                                                    })?;
                                                }
                                                None => {
                                                    let file = AssetListFile::handle_post_list_file(db_service, media_dir, user_id, AssetListFile::ASSET_TYPE_TEXT, AssetListFile::MIME_TEXT_PLAIN, line.as_bytes()).await?;
                                                    let next_id = db_service.next_id().await;
                                                    let mut link: GraphListLink = unsafe { std::mem::zeroed() };
                                                    link.id = next_id.id();
                                                    link.kind = u16::from(KIND_GRAPH_LIST_LINK);
                                                    link.a_id = file.id;
                                                    link.b_id = client_id;
                                                    link.link_type = GraphListLink::LINK_TYPE_ASSET_TYPE_TEXT_CLOCK_OUT;
                                                    db_service.create_with_id(unsafe { std::slice::from_raw_parts((&link as *const GraphListLink) as *const u8, std::mem::size_of::<GraphListLink>()) }).await?;
                                                    next_id.commit();
                                                }
                                            }
                                            Ok(line)
                                        }
                                        .await
                                    }
                                    _ => Err("clock_out takes tasks, medications, marks_noticed, marks, food_and_drink, client_notes, incidents, incidents_reported_to, home_left_safe, clock_out_reason and early_late_reason"),
                                },
                                _ => Err("no such tool"),
                            };
                            match called {
                                Ok(line) => (line, Ok(String::from("clocked out"))),
                                Err(error) => (entry, Err(error)),
                            }
                        },
                    )
                    .await?;
                    answer
                }
            };
            if answer.contains(FIELD) || answer.contains(ENTRY) || answer.contains('\0') {
                return Err("the answer holds a delimiter of the chat or a zero byte");
            }
            let comment = [chrono::Utc::now().timestamp_millis().to_string().as_str(), FIELD, answer.as_str(), NO_PHOTO_REACTION_OR_QUOTE].concat();
            match bot_file {
                Some(bot_file) => {
                    let mut file_name_bytes = [0u8; 24];
                    let file_name = bot_file.file_name(&mut file_name_bytes)?;
                    let mut handle = tokio::fs::OpenOptions::new().append(true).open(std::path::Path::new(media_dir).join(file_name)).await.map_err(|error| {
                        tracing::Span::current().record("message", tracing::field::display(&error));
                        "the bot's reply file could not be opened"
                    })?;
                    tokio::io::AsyncWriteExt::write_all(&mut handle, comment.as_bytes()).await.map_err(|error| {
                        tracing::Span::current().record("message", tracing::field::display(&error));
                        "the bot's reply file could not be written"
                    })?;
                }
                None => {
                    let file = AssetListFile::handle_post_list_file(db_service, media_dir, bot.id, AssetListFile::ASSET_TYPE_TEXT, AssetListFile::MIME_TEXT_PLAIN, comment.as_bytes()).await?;
                    let mut reply: ChatListReply = unsafe { std::mem::zeroed() };
                    reply.post_id = post.id;
                    reply.user_id = bot.id;
                    reply.asset_id = file.id;
                    ChatListReply::handle_post_list_reply(db_service, bot.id, UserListId::USER_TYPE_BOT, reply).await?;
                }
            }
            Ok(())
        }
    }

    pub mod validate_rota {
        use super::super::care::CareListRota;
        use super::super::care::CareListShift;
        use super::super::care::CareValidateRotaDto;
        use super::super::db_service::DbService;
        use super::super::id_service::IdService;
        use super::super::solver_service::ServiceUser;
        use super::super::solver_service::SERVICE_USERS;
        use super::super::solver_service::STAFFS;
        use super::super::solver_service::WHITELISTS;
        use super::super::super::kind::KIND_CARE_LIST_SHIFT;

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

        pub async fn command(db_service: &(impl DbService + IdService), user_id: u64, save: u8, shifts: &[CareListShift]) -> Result<Option<CareListRota>, &'static str> {
            let mut chan_contact_seconds = 0;
            for shift in shifts {
                if SERVICE_USERS.chan.slots.iter().any(|slot| slot.id == shift.slot_id) {
                    chan_contact_seconds += shift.end_time.checked_sub(shift.start_time).ok_or_else(|| {
                        tracing::Span::current().record("message", tracing::field::display(format_args!("the shift of slot {} starts at {} and ends at {}", shift.slot_id, shift.start_time, shift.end_time)));
                        "INVALID_SHIFT_TIME: start_time must be strictly before end_time"
                    })?.saturating_sub(MAX_LATE_SECONDS);
                }
            }
            if chan_contact_seconds < CHAN_CONTACT_SECONDS {
                tracing::Span::current().record("message", tracing::field::display(format_args!("chan's contact time is {chan_contact_seconds} seconds with 15 minutes taken off each shift, fewer than {CHAN_CONTACT_SECONDS}")));
                return Err("CHAN_CONTACT_TIME: chan's contact time must be at least 9 hours, with 15 minutes taken off each shift");
            }
            for shift in shifts {
                let slot = SERVICE_USER_LIST.iter().flat_map(|service_user| service_user.slots).find(|slot| slot.id == shift.slot_id).ok_or_else(|| {
                    tracing::Span::current().record("message", tracing::field::display(format_args!("slot {} of staff {} is no service user's slot", shift.slot_id, shift.staff_id)));
                    "UNKNOWN_SLOT: slot_id is not a slot of any service user"
                })?;
                if shift.start_time < u32::from(slot.earliest_start) * 60 {
                    tracing::Span::current().record("message", tracing::field::display(format_args!("staff {} starts slot {} at {} seconds, its earliest start is minute {}", shift.staff_id, shift.slot_id, shift.start_time, slot.earliest_start)));
                    return Err("EARLY_SHIFT: start_time is before the slot's earliest start");
                }
                if shift.start_time > u32::from(slot.latest_start) * 60 + MAX_LATE_SECONDS {
                    tracing::Span::current().record("message", tracing::field::display(format_args!("staff {} starts slot {} at {} seconds, its latest start is minute {}", shift.staff_id, shift.slot_id, shift.start_time, slot.latest_start)));
                    return Err("LATE_SHIFT: start_time is more than 15 minutes after the slot's latest start");
                }
            }
            for shift in shifts {
                let service_user = SERVICE_USER_LIST.iter().find(|service_user| service_user.slots.iter().any(|slot| slot.id == shift.slot_id)).ok_or_else(|| {
                    tracing::Span::current().record("message", tracing::field::display(format_args!("slot {} of staff {} is no service user's slot", shift.slot_id, shift.staff_id)));
                    "UNKNOWN_SLOT: slot_id is not a slot of any service user"
                })?;
                let (_, whitelist) = STAFF_WHITELISTS.iter().find(|(staff_id, _)| *staff_id == shift.staff_id).ok_or_else(|| {
                    tracing::Span::current().record("message", tracing::field::display(format_args!("staff {} of slot {} is no carer", shift.staff_id, shift.slot_id)));
                    "UNKNOWN_STAFF: staff_id is not a carer"
                })?;
                if !whitelist.contains(&service_user.id) && !whitelist.contains(&shift.slot_id) {
                    tracing::Span::current().record("message", tracing::field::display(format_args!("staff {} is not whitelisted for slot {} of service user {}", shift.staff_id, shift.slot_id, service_user.id)));
                    return Err("WHITELIST_SLOT: the carer is not permitted on this slot");
                }
                for other in shifts {
                    if other.slot_id == shift.slot_id
                        && other.staff_id != shift.staff_id
                        && !STAFF_WHITELISTS.iter().any(|(staff_id, whitelist)| {
                            (*staff_id == shift.staff_id && whitelist.contains(&other.staff_id)) || (*staff_id == other.staff_id && whitelist.contains(&shift.staff_id))
                        })
                    {
                        tracing::Span::current().record("message", tracing::field::display(format_args!("staff {} and staff {} are not whitelisted together on slot {}", shift.staff_id, other.staff_id, shift.slot_id)));
                        return Err("WHITELIST_STAFF: two carers on one slot are not permitted to work together");
                    }
                }
            }
            if save != CareValidateRotaDto::SAVE_TRUE {
                return Ok(None);
            }
            let mut body: CareListRota = unsafe { std::mem::zeroed() };
            body.user_id = user_id;
            body.timestamp = (chrono::Utc::now() + chrono::TimeDelta::hours(24)).timestamp_millis() as u64;
            let care_list_rota = CareListRota::handle_post_list_rota(db_service, body).await?;
            for shift in shifts {
                let next_id = db_service.next_id().await;
                let mut care_list_shift = *shift;
                care_list_shift.id = next_id.id();
                care_list_shift.kind = u16::from(KIND_CARE_LIST_SHIFT);
                care_list_shift.rota_id = care_list_rota.id;
                db_service.create_with_id(unsafe { std::slice::from_raw_parts((&care_list_shift as *const CareListShift) as *const u8, std::mem::size_of::<CareListShift>()) }).await?;
                next_id.commit();
            }
            Ok(Some(care_list_rota))
        }
    }
}

