use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::locale::list_lang::{LocaleListLang, KIND_LOCALE_LIST_LANG};
pub(crate) async fn list_lang(
    db_service: &impl DbService,
    wanted: &LocaleListLang,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<LocaleListLang>; 1000],
) -> Result<usize, &'static str> {
    let count = db_service
        .filter1000(
            KIND_LOCALE_LIST_LANG,
            |locale_list_lang: &LocaleListLang| {
                locale_list_lang.passes_filter(wanted, ops)
            },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|locale_list_lang| {
            unsafe { locale_list_lang.assume_init_mut() }.list_lang()
        });
    Ok(count)
}
pub(crate) async fn post_list_lang(
    db_service: &(impl DbService + IdService),
    body: LocaleListLang,
) -> Result<LocaleListLang, &'static str> {
    let next_id = db_service.next_id().await;
    let mut locale_list_lang = body;
    locale_list_lang.id = next_id.id();
    locale_list_lang.kind = u16::from(KIND_LOCALE_LIST_LANG);
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&locale_list_lang as *const LocaleListLang) as *const u8,
                std::mem::size_of::<LocaleListLang>(),
            )
        })
        .await?;
    next_id.commit();
    locale_list_lang.post_list_lang();
    Ok(locale_list_lang)
}
pub(crate) async fn put_list_lang(
    db_service: &impl DbService,
    body: LocaleListLang,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<LocaleListLang>(body.id).await? {
        Some(_) => {
            let mut locale_list_lang = body;
            locale_list_lang.kind = u16::from(KIND_LOCALE_LIST_LANG);
            locale_list_lang.put_list_lang();
            db_service
                .update_with_id(
                    locale_list_lang.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&locale_list_lang as *const LocaleListLang) as *const u8,
                            std::mem::size_of::<LocaleListLang>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_lang_code2(
    db_service: &impl DbService,
    id: u64,
    code2: [u8; 2],
) -> Result<Option<()>, &'static str> {
    match db_service.id::<LocaleListLang>(id).await? {
        Some(mut locale_list_lang) => {
            locale_list_lang.code2 = code2;
            locale_list_lang.patch_list_lang_code2();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&locale_list_lang as *const LocaleListLang) as *const u8,
                            std::mem::size_of::<LocaleListLang>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
