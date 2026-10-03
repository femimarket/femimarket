use super::*;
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
        Some(
            file,
        ) if file.kind == u16::from(KIND_ASSET_LIST_FILE)
            && file.asset_type == AssetListFile::ASSET_TYPE_TEXT
            && file.user_id == user_id => file,
        _ => return Err("no text file of this user"),
    };
    let mut file_name_bytes = [0u8; 24];
    let file_name = prompt_file.file_name(&mut file_name_bytes)?;
    let prompt = tokio::fs::read_to_string(
            std::path::Path::new(media_dir).join(file_name),
        )
        .await
        .map_err(|error| {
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
    let mut found_slots: [std::mem::MaybeUninit<CareListSlot>; 1000] = unsafe {
        std::mem::MaybeUninit::uninit().assume_init()
    };
    let slot_count = db_service
        .filter1000(
            KIND_CARE_LIST_SLOT,
            |slot: &CareListSlot| slot.availability / 5 == day,
            &mut found_slots,
        )
        .await?;
    let slots = unsafe {
        std::slice::from_raw_parts(
            found_slots.as_ptr() as *const CareListSlot,
            slot_count,
        )
    };
    let mut found_staffs: [std::mem::MaybeUninit<UserListId>; 1000] = unsafe {
        std::mem::MaybeUninit::uninit().assume_init()
    };
    let staff_count = db_service
        .filter1000(
            KIND_USER_LIST_ID,
            |id: &UserListId| id.user_type == UserListId::USER_TYPE_STAFF,
            &mut found_staffs,
        )
        .await?;
    let staffs = unsafe {
        std::slice::from_raw_parts(
            found_staffs.as_ptr() as *const UserListId,
            staff_count,
        )
    };
    let mut found_metas: [std::mem::MaybeUninit<UserListMeta>; 1000] = unsafe {
        std::mem::MaybeUninit::uninit().assume_init()
    };
    let meta_count = db_service
        .filter1000(
            KIND_USER_LIST_META,
            |meta: &UserListMeta| {
                meta.availability >> (day * 5) & 0x1f != 0
                    && staffs.iter().any(|staff| staff.id == meta.user_id)
            },
            &mut found_metas,
        )
        .await?;
    let metas = unsafe {
        std::slice::from_raw_parts(
            found_metas.as_ptr() as *const UserListMeta,
            meta_count,
        )
    };
    let mut found_personals: [std::mem::MaybeUninit<UserListPersonal>; 1000] = unsafe {
        std::mem::MaybeUninit::uninit().assume_init()
    };
    let personal_count = db_service
        .limit1000(KIND_USER_LIST_PERSONAL, &mut found_personals)
        .await?;
    let personals = unsafe {
        std::slice::from_raw_parts(
            found_personals.as_ptr() as *const UserListPersonal,
            personal_count,
        )
    };
    let mut found_whitelists: [std::mem::MaybeUninit<CareListWhitelist>; 1000] = unsafe {
        std::mem::MaybeUninit::uninit().assume_init()
    };
    let mut found_shifts: [std::mem::MaybeUninit<CareListShift>; 1000] = unsafe {
        std::mem::MaybeUninit::uninit().assume_init()
    };
    let mut shift_count = db_service
        .filter1000(
            KIND_CARE_LIST_SHIFT,
            |shift: &CareListShift| shift.rota_id == rota_id,
            &mut found_shifts,
        )
        .await?;
    if slot_count == 1000 || staff_count == 1000 || meta_count == 1000
        || personal_count == 1000 || shift_count == 1000
    {
        return Err("a read of 1,000 records is cut short");
    }
    let name = |user_id: u64| match personals
        .iter()
        .find(|personal| personal.user_id == user_id)
    {
        Some(personal) => {
            [&personal.first_name, &personal.last_name]
                .map(|bytes| match bytes.split(|byte| *byte == 0).next() {
                    Some(part) => String::from_utf8_lossy(part).into_owned(),
                    None => String::new(),
                })
                .join(" ")
        }
        None => String::from("no name"),
    };
    let mut context = String::new();
    write!(
        context,
        "Day: {}\n\nCarers working this day, as carer id, name, parts worked:\n",
        DAYS[usize::from(day)]
    )
        .map_err(|_| WRITE_FAILED)?;
    for meta in metas {
        write!(context, "{}, {},", meta.user_id, name(meta.user_id))
            .map_err(|_| WRITE_FAILED)?;
        for part in 0..5u8 {
            if meta.availability >> (day * 5 + part) & 1 != 0 {
                write!(context, " {}", PARTS[usize::from(part)])
                    .map_err(|_| WRITE_FAILED)?;
            }
        }
        context.push('\n');
    }
    context
        .push_str(
            "\nVisits of this day, as slot id, service user, part, earliest start, latest start, minutes long, carers needed:\n",
        );
    for slot in slots {
        write!(
            context, "{}, {}, {}, {:02}:{:02}, {:02}:{:02}, {}, {}\n", slot.id, name(slot
            .user_id), PARTS[usize::from(slot.availability % 5)], slot.earliest_start /
            60, slot.earliest_start % 60, slot.latest_start / 60, slot.latest_start % 60,
            slot.duration_mins, slot.staffs_required,
        )
            .map_err(|_| WRITE_FAILED)?;
    }
    context.push_str("\nShifts of this day, as slot id, carer id, start, end:\n");
    for shift in unsafe {
        std::slice::from_raw_parts(
            found_shifts.as_ptr() as *const CareListShift,
            shift_count,
        )
    } {
        if slots.iter().any(|slot| slot.id == shift.slot_id) {
            write!(
                context, "{}, {}, {:02}:{:02}, {:02}:{:02}\n", shift.slot_id, shift
                .staff_id, shift.start_time / 3600, shift.start_time % 3600 / 60, shift
                .end_time / 3600, shift.end_time % 3600 / 60
            )
                .map_err(|_| WRITE_FAILED)?;
        }
    }
    write!(
        context,
        "\nThe validator says: {}\n{}\nThe conversation so far, oldest line first. Answer its last Manager line. A change an earlier Assistant line names is in the rota only when the shifts above show it.\n{}",
        match crate ::commands::validate_rota::command(db_service, user_id,
        CareValidateRotaDto::SAVE_FALSE, unsafe { std::slice::from_raw_parts(found_shifts
        .as_ptr() as * const CareListShift, shift_count) }). await { Ok(_) => "OK",
        Err(error) => error, }, match rota.timestamp { 0 => "", _ =>
        "\nThis rota is published and cannot be changed.\n", }, prompt.trim(),
    )
        .map_err(|_| WRITE_FAILED)?;
    let list_permitted_staff = serde_json::json!(
        { "name" : "list_permitted_staff", "description" :
        "List the ids of the carers who are permitted to do one visit.", "input_schema" :
        { "type" : "object", "properties" : { "slot_id" : { "type" : "integer",
        "description" : "The visit's slot id." } }, "required" : ["slot_id"], }, }
    );
    let tools = match rota.timestamp {
        0 => {
            serde_json::json!(
                [list_permitted_staff, { "name" : "set_shift", "description" :
                "Put a carer on a visit from a start time to an end time. If that carer already has a shift on that visit, its times are changed. Answers with the validator's verdict on the whole rota.",
                "input_schema" : { "type" : "object", "properties" : { "slot_id" : {
                "type" : "integer", "description" : "The visit's slot id." }, "staff_id"
                : { "type" : "integer", "description" : "The carer's id." }, "start_time"
                : { "type" : "string", "description" : "When the carer starts, HH:MM." },
                "end_time" : { "type" : "string", "description" :
                "When the carer leaves, HH:MM." }, }, "required" : ["slot_id",
                "staff_id", "start_time", "end_time"], }, }, { "name" : "replace_staff",
                "description" :
                "Give one carer's shift on a visit to another carer, keeping its times. Answers with the validator's verdict on the whole rota.",
                "input_schema" : { "type" : "object", "properties" : { "slot_id" : {
                "type" : "integer", "description" : "The visit's slot id." }, "staff_id"
                : { "type" : "integer", "description" :
                "The carer who has the shift now." }, "new_staff_id" : { "type" :
                "integer", "description" : "The carer who takes it over." }, },
                "required" : ["slot_id", "staff_id", "new_staff_id"], }, },]
            )
        }
        _ => serde_json::json!([list_permitted_staff]),
    };
    let (_, answer) = crate::commands::ai_loop::command(
            anthropic_url,
            anthropic_api_key,
            anthropic_model,
            SYSTEM,
            &tools,
            vec![serde_json::json!({ "role" : "user", "content" : context })],
            (&mut found_whitelists, &mut found_shifts, &mut shift_count),
            |mut draft, name: String, input: serde_json::Value| async move {
                let (found_whitelists, found_shifts, shift_count) = (
                    &mut *draft.0,
                    &mut *draft.1,
                    &mut *draft.2,
                );
                let called: Result<String, &'static str> = match (
                    name.as_str(),
                    rota.timestamp,
                ) {
                    ("list_permitted_staff", _) => {
                        match input["slot_id"].as_u64() {
                            Some(
                                slot_id,
                            ) if slots.iter().any(|slot| slot.id == slot_id) => {
                                let whitelist_count = db_service
                                    .filter1000(
                                        KIND_CARE_LIST_WHITELIST,
                                        |whitelist: &CareListWhitelist| {
                                            whitelist.b_kind == CareListWhitelist::B_KIND_SHIFT
                                                && whitelist.b_id == slot_id
                                        },
                                        found_whitelists,
                                    )
                                    .await;
                                match whitelist_count {
                                    Ok(whitelist_count) => {
                                        let mut text = String::from(
                                            "carer ids permitted on this visit:",
                                        );
                                        found_whitelists[..whitelist_count]
                                            .iter()
                                            .try_for_each(|whitelist| {
                                                write!(
                                                    text, " {}", unsafe { whitelist.assume_init_ref() }
                                                    .staff_id
                                                )
                                            })
                                            .map_err(|_| WRITE_FAILED)
                                            .map(|()| text)
                                    }
                                    Err(error) => Err(error),
                                }
                            }
                            _ => Err("slot_id is not a visit of this day"),
                        }
                    }
                    ("set_shift", 0) => {
                        match (
                            input["slot_id"].as_u64(),
                            input["staff_id"].as_u64(),
                            input["start_time"]
                                .as_str()
                                .map(|text| chrono::NaiveTime::parse_from_str(
                                    text,
                                    "%H:%M",
                                )),
                            input["end_time"]
                                .as_str()
                                .map(|text| chrono::NaiveTime::parse_from_str(
                                    text,
                                    "%H:%M",
                                )),
                        ) {
                            (
                                Some(slot_id),
                                Some(staff_id),
                                Some(Ok(start)),
                                Some(Ok(end)),
                            ) => {
                                let shifts = unsafe {
                                    std::slice::from_raw_parts_mut(
                                        found_shifts.as_mut_ptr() as *mut CareListShift,
                                        *shift_count,
                                    )
                                };
                                match shifts
                                    .iter_mut()
                                    .find(|shift| {
                                        shift.slot_id == slot_id && shift.staff_id == staff_id
                                    })
                                {
                                    _ if !slots.iter().any(|slot| slot.id == slot_id) => {
                                        Err("slot_id is not a visit of this day")
                                    }
                                    _ if !metas.iter().any(|meta| meta.user_id == staff_id) => {
                                        Err("staff_id is not a carer working this day")
                                    }
                                    _ if start >= end => {
                                        Err("start_time must be before end_time")
                                    }
                                    Some(shift) => {
                                        shift.start_time = start.num_seconds_from_midnight();
                                        shift.end_time = end.num_seconds_from_midnight();
                                        Ok(String::new())
                                    }
                                    None if *shift_count == 1000 => Err("the rota is full"),
                                    None => {
                                        let mut shift: CareListShift = unsafe {
                                            std::mem::zeroed()
                                        };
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
                            _ => {
                                Err(
                                    "set_shift takes slot_id, staff_id, and start_time and end_time as HH:MM",
                                )
                            }
                        }
                    }
                    ("replace_staff", 0) => {
                        match (
                            input["slot_id"].as_u64(),
                            input["staff_id"].as_u64(),
                            input["new_staff_id"].as_u64(),
                        ) {
                            (Some(slot_id), Some(staff_id), Some(new_staff_id)) => {
                                let shifts = unsafe {
                                    std::slice::from_raw_parts_mut(
                                        found_shifts.as_mut_ptr() as *mut CareListShift,
                                        *shift_count,
                                    )
                                };
                                match shifts
                                    .iter()
                                    .position(|shift| {
                                        shift.slot_id == slot_id && shift.staff_id == staff_id
                                    })
                                {
                                    _ if !slots.iter().any(|slot| slot.id == slot_id) => {
                                        Err("slot_id is not a visit of this day")
                                    }
                                    _ if !metas
                                        .iter()
                                        .any(|meta| meta.user_id == new_staff_id) => {
                                        Err("new_staff_id is not a carer working this day")
                                    }
                                    _ if shifts
                                        .iter()
                                        .any(|shift| {
                                            shift.slot_id == slot_id && shift.staff_id == new_staff_id
                                        }) => Err("new_staff_id already has a shift on this visit"),
                                    Some(position) => {
                                        shifts[position].staff_id = new_staff_id;
                                        Ok(String::new())
                                    }
                                    None => Err("staff_id has no shift on this visit"),
                                }
                            }
                            _ => {
                                Err(
                                    "replace_staff takes slot_id, staff_id and new_staff_id",
                                )
                            }
                        }
                    }
                    _ => Err("no such tool"),
                };
                let outcome = match called {
                    Ok(text) if text.is_empty() => {
                        Ok(
                            [
                                "done. The validator says: ",
                                match crate::commands::validate_rota::command(
                                        db_service,
                                        user_id,
                                        CareValidateRotaDto::SAVE_FALSE,
                                        unsafe {
                                            std::slice::from_raw_parts(
                                                found_shifts.as_ptr() as *const CareListShift,
                                                *shift_count,
                                            )
                                        },
                                    )
                                    .await
                                {
                                    Ok(_) => "OK",
                                    Err(error) => error,
                                },
                            ]
                                .concat(),
                        )
                    }
                    called => called,
                };
                (draft, outcome)
            },
        )
        .await?;
    let mut bytes = Vec::with_capacity((answer.len() / 64 + 1) * 64 + shift_count * 64);
    bytes.extend_from_slice(answer.as_bytes());
    bytes.resize((answer.len() / 64 + 1) * 64, 0);
    bytes
        .extend_from_slice(unsafe {
            std::slice::from_raw_parts(
                found_shifts.as_ptr() as *const u8,
                shift_count * 64,
            )
        });
    Ok(bytes)
}
