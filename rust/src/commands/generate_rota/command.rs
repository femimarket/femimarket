use super::*;
pub async fn command(
    db_service: &(impl DbService + IdService),
    media_dir: &str,
    rota_model: &str,
    user_id: u64,
    user_type: u8,
    post_id: u64,
    records_text_id: u64,
    strictness: u8,
    favor: u8,
    lawless: u8,
    compute: u8,
) -> Result<(), &'static str> {
    if user_type != UserListId::USER_TYPE_MANAGEMENT {
        return Err("only management may generate a rota");
    }
    if compute == 0 || compute > MAX_STRATEGIES {
        return Err("compute is 1 to 4");
    }
    if strictness > 100 || favor > 100 || lawless > 100 {
        return Err("strictness, favor and lawless are 0 to 100");
    }
    if favor != 0 && records_text_id == 0 {
        return Err("favor needs the clock records text");
    }
    let post = match db_service.id::<ChatListPost>(post_id).await? {
        Some(post) if post.kind == u16::from(KIND_CHAT_LIST_POST) && post.user_id == user_id => {
            post
        }
        _ => return Err("no chat of this user"),
    };
    if post.post_type != ChatListPost::POST_TYPE_ROTA {
        return Err("the chat is not a rota chat");
    }
    let records_file = match records_text_id {
        0 => None,
        _ => match db_service.id::<AssetListFile>(records_text_id).await? {
            Some(file)
                if file.kind == u16::from(KIND_ASSET_LIST_FILE)
                    && file.asset_type == AssetListFile::ASSET_TYPE_TEXT
                    && file.user_id == user_id =>
            {
                Some(file)
            }
            _ => return Err("the clock records text is not a text file of this user"),
        },
    };
    let bot = bot_of(db_service).await?;
    let now = chrono::Utc::now().timestamp_millis();
    let (rules, travel) = engine_files(db_service, user_id).await?;
    let mut rules_name_bytes = [0u8; 24];
    let rules_name = rules.file_name(&mut rules_name_bytes)?;
    let mut rules_path_bytes = [0u8; 1024];
    let mut rules_path = Written {
        bytes: &mut rules_path_bytes,
        len: 0,
    };
    write!(rules_path, "{}/{}", media_dir, rules_name).map_err(|_| OVERFLOW)?;
    let rules_text = tokio::fs::read_to_string(rules_path.text())
        .await
        .map_err(|error| {
            tracing::Span::current().record("message", tracing::field::display(&error));
            "the rules file could not be read"
        })?;
    let mut travel_name_bytes = [0u8; 24];
    let travel_name = travel.file_name(&mut travel_name_bytes)?;
    let mut travel_path_bytes = [0u8; 1024];
    let mut travel_path = Written {
        bytes: &mut travel_path_bytes,
        len: 0,
    };
    write!(travel_path, "{}/{}", media_dir, travel_name).map_err(|_| OVERFLOW)?;
    let travel_text = tokio::fs::read_to_string(travel_path.text())
        .await
        .map_err(|error| {
            tracing::Span::current().record("message", tracing::field::display(&error));
            "the travel file could not be read"
        })?;
    let records_text = match records_file {
        Some(records) => {
            let mut records_name_bytes = [0u8; 24];
            let records_name = records.file_name(&mut records_name_bytes)?;
            let mut records_path_bytes = [0u8; 1024];
            let mut records_path = Written {
                bytes: &mut records_path_bytes,
                len: 0,
            };
            write!(records_path, "{}/{}", media_dir, records_name).map_err(|_| OVERFLOW)?;
            Some(
                tokio::fs::read_to_string(records_path.text())
                    .await
                    .map_err(|error| {
                        tracing::Span::current().record("message", tracing::field::display(&error));
                        "the clock records file could not be read"
                    })?,
            )
        }
        None => None,
    };
    dial(
        rules_path.text(),
        rules_text.as_bytes(),
        records_text.as_deref().map(str::as_bytes),
        strictness,
        favor,
        lawless,
    )
    .await?;
    let dialled = tokio::fs::read_to_string(rules_path.text())
        .await
        .map_err(|error| {
            tracing::Span::current().record("message", tracing::field::display(&error));
            "the rules file could not be read back"
        })?;
    let solve = solve_days(dialled.as_bytes())?;
    if solve == 0 {
        return append_bot_comment(
            db_service,
            media_dir,
            post_id,
            bot.id,
            now + 2,
            "no rota: the input names no day to make a rota for",
        )
        .await;
    }
    let cores = std::thread::available_parallelism()
        .map_err(|_| "the machine's core count could not be read")?
        .get();
    let seconds = (SOLVE_SECONDS * u64::from(compute) / u64::from(MAX_STRATEGIES)).max(1);
    let workers = (cores * usize::from(compute) / usize::from(MAX_STRATEGIES)).max(1);
    for day in 0..7u8 {
        if solve & (1 << day) == 0 {
            continue;
        }
        let time = now + 2 + i64::from(day) * 8;
        let mut data_path_bytes = [0u8; 1024];
        let mut data_path = Written {
            bytes: &mut data_path_bytes,
            len: 0,
        };
        write!(
            data_path,
            "{}/rota-{}-{}-generate.dzn",
            std::env::temp_dir().display(),
            rules.id,
            day
        )
        .map_err(|_| OVERFLOW)?;
        if !solver_input(
            db_service,
            media_dir,
            post_id,
            bot.id,
            time,
            dialled.as_bytes(),
            travel_text.as_bytes(),
            day,
            data_path.text(),
        )
        .await?
        {
            continue;
        }
        let (one, two, three, four) = tokio::join!(
            solve_strategy(
                compute >= 1,
                1,
                rota_model,
                data_path.text(),
                seconds * 1000,
                workers
            ),
            solve_strategy(
                compute >= 2,
                2,
                rota_model,
                data_path.text(),
                seconds * 1000,
                workers
            ),
            solve_strategy(
                compute >= 3,
                3,
                rota_model,
                data_path.text(),
                seconds * 1000,
                workers
            ),
            solve_strategy(
                compute >= 4,
                4,
                rota_model,
                data_path.text(),
                seconds * 1000,
                workers
            ),
        );
        let mut seed = 1i64;
        for output in &[one?, two?, three?, four?] {
            match output {
                Some(output) => {
                    report_strategy(
                        db_service,
                        media_dir,
                        post_id,
                        bot.id,
                        time + seed,
                        dialled.as_bytes(),
                        day,
                        output,
                        seconds,
                    )
                    .await?
                }
                None => {}
            }
            seed += 1;
        }
    }
    Ok(())
}
