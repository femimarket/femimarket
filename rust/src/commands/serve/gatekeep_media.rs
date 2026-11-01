use super::*;
pub(super) async fn gatekeep_media(
    care_state: AppState,
    music_state: AppState,
    timesheet_state: AppState,
    rota_state: AppState,
    asset_state: AppState,
    mut request: Request,
    next: Next,
) -> Response {
    use crate::asset::list_file::AssetListFile;
    use crate::chat::list_post::ChatListPost;
    use crate::chat::list_reply::ChatListReply;
    use crate::db_service::DbService;
    use crate::ui::list_instance::UiListInstance;
    use crate::user::list_id::UserListId;
    use axum::response::IntoResponse;
    use axum_extra::headers::HeaderMapExt;
    let bearer = request
        .headers()
        .typed_get::<
            axum_extra::headers::Authorization<
                axum_extra::headers::authorization::Bearer,
            >,
        >();
    let basic = request
        .headers()
        .typed_get::<axum_extra::headers::Authorization<axum_extra::headers::authorization::Basic>>(
        );
    let log_state = request.extensions_mut().remove::<AppState>();
    let path = std::path::Path::new(request.uri().path());
    let html = path
        .extension()
        .is_some_and(|extension| extension == "html");
    let name = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .map(|stem| stem.parse::<u64>());
    let parent = path.parent().and_then(|folder| folder.to_str());
    let asset_folder = parent.is_some_and(|folder| folder.ends_with("/asset"));
    let folder = match parent.map(|folder| folder.trim_end_matches("/asset")) {
        Some("/care") => Some(&care_state),
        Some("/music") => Some(&music_state),
        Some("/timesheet") => Some(&timesheet_state),
        Some("/rota") => Some(&rota_state),
        Some("/log") => log_state.as_ref(),
        _ => None,
    };
    let gated = html
        || path
            .extension()
            .is_some_and(|extension| extension == "txt" || extension == "hcl");
    if asset_folder {
        let Some(file_name) = path.file_name().and_then(|file| file.to_str()) else {
            return (StatusCode::NOT_FOUND, "this address names no file").into_response();
        };
        let mut asset_path = [0u8; 512];
        let mut unwritten = &mut asset_path[..];
        if std::io::Write::write_fmt(&mut unwritten, format_args!("/asset/{file_name}")).is_err() {
            return (
                StatusCode::NOT_FOUND,
                "this file name is longer than 512 bytes",
            )
                .into_response();
        }
        let asset_written = 512 - unwritten.len();
        match std::str::from_utf8(&asset_path[..asset_written]).map(axum::http::Uri::try_from) {
            Ok(Ok(asset_uri)) => *request.uri_mut() = asset_uri,
            _ => {
                return (StatusCode::NOT_FOUND, "this file name is not a path").into_response();
            }
        }
    }
    let mut response = next.run(request).await;
    if !gated {
        return response;
    }
    response.headers_mut().insert(
        axum::http::header::CACHE_CONTROL,
        axum::http::HeaderValue::from_static("no-cache"),
    );
    let (asset_id, state) = match (name, folder) {
        (Some(Ok(asset_id)), Some(state)) => (asset_id, state),
        (Some(Err(error)), _) => {
            tracing::Span::current().record("message", tracing::field::display(&error));
            return (
                StatusCode::NOT_FOUND,
                "this text file's name is not an asset id",
            )
                .into_response();
        }
        _ => {
            return (
                StatusCode::NOT_FOUND,
                "this text file is in no data file's folder",
            )
                .into_response();
        }
    };
    let store = if asset_folder { &asset_state } else { state };
    let asset = match store.database.id::<AssetListFile>(asset_id).await {
        Ok(Some(asset))
            if asset.kind == u16::from(crate::asset::list_file::KIND_ASSET_LIST_FILE) =>
        {
            asset
        }
        Ok(_) => {
            return (StatusCode::NOT_FOUND, "this text file has no asset row").into_response();
        }
        Err(error) => return (StatusCode::INTERNAL_SERVER_ERROR, error).into_response(),
    };
    if asset.permission == AssetListFile::PERMISSION_PASSWORD {
        use tokio::io::AsyncReadExt;
        let mut password_path = [0u8; 1024];
        let mut unwritten = &mut password_path[..];
        if std::io::Write::write_fmt(
            &mut unwritten,
            format_args!("{}/{}-password.txt", state.media_dir, asset_id),
        )
        .is_err()
        {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the password file path is longer than 1,024 bytes",
            )
                .into_response();
        }
        let written = 1024 - unwritten.len();
        let Ok(password_file) = std::str::from_utf8(&password_path[..written]) else {
            return (
                StatusCode::INTERNAL_SERVER_ERROR,
                "the password file path is not utf-8",
            )
                .into_response();
        };
        let mut stored = [0u8; 257];
        let stored_len = match tokio::fs::File::open(password_file).await {
            Ok(mut file) => match file.read(&mut stored).await {
                Ok(stored_len) => stored_len,
                Err(error) => {
                    tracing::Span::current().record("message", tracing::field::display(&error));
                    return (
                        StatusCode::INTERNAL_SERVER_ERROR,
                        "the password file could not be read",
                    )
                        .into_response();
                }
            },
            Err(error) => {
                tracing::Span::current().record("message", tracing::field::display(&error));
                return (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "the password file could not be opened",
                )
                    .into_response();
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
            refused.headers_mut().insert(
                axum::http::header::WWW_AUTHENTICATE,
                axum::http::HeaderValue::from_static(
                    "Basic realm=\"Timesheet\", charset=\"UTF-8\"",
                ),
            );
            return refused;
        };
        let everyone = UserListId::MASK_USER_TYPE_SERVICE_USER
            | UserListId::MASK_USER_TYPE_STAFF
            | UserListId::MASK_USER_TYPE_CANDIDATE
            | UserListId::MASK_USER_TYPE_MANAGEMENT
            | UserListId::MASK_USER_TYPE_COMPANY;
        return match state
            .require(
                bearer.token(),
                &tracing::Span::current(),
                everyone,
                "only a user may get a page",
            )
            .await
        {
            Ok(user_list_id)
                if user_list_id.user_type == UserListId::USER_TYPE_MANAGEMENT
                    || user_list_id.id == asset.user_id =>
            {
                response
            }
            Ok(_) => (
                StatusCode::FORBIDDEN,
                "only management or the person who saved this page may get it",
            )
                .into_response(),
            Err(refused) => refused.into_response(),
        };
    }
    let Some(bearer) = bearer else {
        if asset.permission == AssetListFile::PERMISSION_PUBLIC {
            return response;
        }
        return StatusCode::UNAUTHORIZED.into_response();
    };
    let everyone = UserListId::MASK_USER_TYPE_SERVICE_USER
        | UserListId::MASK_USER_TYPE_STAFF
        | UserListId::MASK_USER_TYPE_CANDIDATE
        | UserListId::MASK_USER_TYPE_MANAGEMENT
        | UserListId::MASK_USER_TYPE_COMPANY;
    let user_list_id = match state
        .require(
            bearer.token(),
            &tracing::Span::current(),
            everyone,
            "only a user may get a text file",
        )
        .await
    {
        Ok(user_list_id) => user_list_id,
        Err(refused) => return refused.into_response(),
    };
    if asset_folder {
        if user_list_id.user_type == UserListId::USER_TYPE_MANAGEMENT
            || asset.permission == AssetListFile::PERMISSION_PUBLIC
            || (asset.permission == AssetListFile::PERMISSION_STAFF
                && user_list_id.user_type == UserListId::USER_TYPE_STAFF)
        {
            return response;
        }
        return (
            StatusCode::FORBIDDEN,
            "only management or staff may get this screen",
        )
            .into_response();
    }
    let mut found: [std::mem::MaybeUninit<UserListId>; 1000] =
        unsafe { std::mem::MaybeUninit::uninit().assume_init() };
    let owners = match state
        .database
        .filter1000(
            crate::user::list_id::KIND_USER_LIST_ID,
            |owner: &UserListId| owner.asset_id == asset_id && asset_id != 0,
            &mut found,
        )
        .await
    {
        Ok(owners) => owners,
        Err(error) => return (StatusCode::INTERNAL_SERVER_ERROR, error).into_response(),
    };
    if user_list_id.user_type == UserListId::USER_TYPE_MANAGEMENT
        || found[..owners]
            .iter()
            .any(|owner| unsafe { owner.assume_init_ref() }.id == user_list_id.id)
    {
        return response;
    }
    if asset.permission == AssetListFile::PERMISSION_PUBLIC
        || (asset.permission == AssetListFile::PERMISSION_STAFF
            && user_list_id.user_type == UserListId::USER_TYPE_STAFF)
    {
        return response;
    }
    let mut found_instances: [std::mem::MaybeUninit<UiListInstance>; 1000] =
        unsafe { std::mem::MaybeUninit::uninit().assume_init() };
    let instances = match state
        .database
        .filter1000(
            crate::ui::list_instance::KIND_UI_LIST_INSTANCE,
            |instance: &UiListInstance| instance.asset_id == asset_id,
            &mut found_instances,
        )
        .await
    {
        Ok(instances) => instances,
        Err(error) => return (StatusCode::INTERNAL_SERVER_ERROR, error).into_response(),
    };
    if instances > 0 {
        let instance = unsafe { found_instances[0].assume_init_ref() };
        return match AppState::require_owner(
            &user_list_id,
            &tracing::Span::current(),
            instance.user_id,
            "only management or the user whose instance it is may get this text file",
        ) {
            Ok(()) => response,
            Err(refused) => refused.into_response(),
        };
    }
    let mut found_replies: [std::mem::MaybeUninit<ChatListReply>; 1000] =
        unsafe { std::mem::MaybeUninit::uninit().assume_init() };
    let replies = match state
        .database
        .filter1000(
            crate::chat::list_reply::KIND_CHAT_LIST_REPLY,
            |reply: &ChatListReply| reply.asset_id == asset_id,
            &mut found_replies,
        )
        .await
    {
        Ok(replies) => replies,
        Err(error) => return (StatusCode::INTERNAL_SERVER_ERROR, error).into_response(),
    };
    let replies = unsafe {
        std::slice::from_raw_parts(found_replies.as_ptr() as *const ChatListReply, replies)
    };
    let mut found_posts: [std::mem::MaybeUninit<ChatListPost>; 1000] =
        unsafe { std::mem::MaybeUninit::uninit().assume_init() };
    let own_posts = match state
        .database
        .filter1000(
            crate::chat::list_post::KIND_CHAT_LIST_POST,
            |post: &ChatListPost| {
                post.user_id == user_list_id.id
                    && replies.iter().any(|reply| reply.post_id == post.id)
            },
            &mut found_posts,
        )
        .await
    {
        Ok(own_posts) => own_posts,
        Err(error) => return (StatusCode::INTERNAL_SERVER_ERROR, error).into_response(),
    };
    if own_posts > 0 {
        return response;
    }
    let mut found_invites: [std::mem::MaybeUninit<crate::graph::list_link::GraphListLink>; 1000] =
        unsafe { std::mem::MaybeUninit::uninit().assume_init() };
    let invites = match state
        .database
        .filter1000(
            crate::graph::list_link::KIND_GRAPH_LIST_LINK,
            |link: &crate::graph::list_link::GraphListLink| {
                link.link_type
                    == crate::graph::list_link::GraphListLink::LINK_TYPE_CHAT_LIST_POST_RECIPIENT
                    && link.b_id == user_list_id.id
                    && replies.iter().any(|reply| reply.post_id == link.a_id)
            },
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
    (
        StatusCode::FORBIDDEN,
        "only management, the person it belongs to, any user when the file is linked for logged-in users, or the owner or an invited person of its chat may get this text file",
    )
        .into_response()
}
