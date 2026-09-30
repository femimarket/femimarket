use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::locale::list_word::{LocaleListWord, KIND_LOCALE_LIST_WORD};
pub(crate) async fn list_word(
    db_service: &impl DbService,
    wanted: &LocaleListWord,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<LocaleListWord>; 1000],
) -> Result<usize, &'static str> {
    let count = db_service
        .filter1000(
            KIND_LOCALE_LIST_WORD,
            |locale_list_word: &LocaleListWord| {
                locale_list_word.passes_filter(wanted, ops)
            },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|locale_list_word| {
            unsafe { locale_list_word.assume_init_mut() }.list_word()
        });
    Ok(count)
}
pub(crate) async fn post_list_word(
    db_service: &(impl DbService + IdService),
    body: LocaleListWord,
) -> Result<LocaleListWord, &'static str> {
    let next_id = db_service.next_id().await;
    let mut locale_list_word = body;
    locale_list_word.id = next_id.id();
    locale_list_word.kind = u16::from(KIND_LOCALE_LIST_WORD);
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&locale_list_word as *const LocaleListWord) as *const u8,
                std::mem::size_of::<LocaleListWord>(),
            )
        })
        .await?;
    next_id.commit();
    locale_list_word.post_list_word();
    Ok(locale_list_word)
}
pub(crate) async fn put_list_word(
    db_service: &impl DbService,
    body: LocaleListWord,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<LocaleListWord>(body.id).await? {
        Some(_) => {
            let mut locale_list_word = body;
            locale_list_word.kind = u16::from(KIND_LOCALE_LIST_WORD);
            locale_list_word.put_list_word();
            db_service
                .update_with_id(
                    locale_list_word.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&locale_list_word as *const LocaleListWord) as *const u8,
                            std::mem::size_of::<LocaleListWord>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_word_lang_id(
    db_service: &impl DbService,
    id: u64,
    lang_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<LocaleListWord>(id).await? {
        Some(mut locale_list_word) => {
            locale_list_word.lang_id = lang_id;
            locale_list_word.patch_list_word_lang_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&locale_list_word as *const LocaleListWord) as *const u8,
                            std::mem::size_of::<LocaleListWord>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_word_text(
    db_service: &impl DbService,
    id: u64,
    text: [u8; 40],
) -> Result<Option<()>, &'static str> {
    match db_service.id::<LocaleListWord>(id).await? {
        Some(mut locale_list_word) => {
            locale_list_word.text = text;
            locale_list_word.patch_list_word_text();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&locale_list_word as *const LocaleListWord) as *const u8,
                            std::mem::size_of::<LocaleListWord>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
