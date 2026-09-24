use rust::db_service::DbService;
use rust::db_service::FixedNativeRecord;
use rust::file::FileDbService;

async fn rows<T: FixedNativeRecord>(file: &str) -> Vec<T> {
    let directory = std::env::var("DATABASE_DIR").expect("DATABASE_DIR");
    let path = format!("{directory}/{file}");
    let length = std::fs::metadata(&path).map(|found| found.len()).expect("the record's file");
    let stride = std::mem::size_of::<T>() as u64;
    assert_eq!(length % stride, 0, "{file} holds {length} bytes and the record is {stride}, so the rows on disk are not this record");
    let service = FileDbService::new::<T>(&path).await.expect("open the record's file");
    let mut found = unsafe { Box::<[std::mem::MaybeUninit<T>; 1000]>::new_uninit().assume_init() };
    let count = service.limit1000(&mut found).await.expect("read the record's file");
    assert_eq!(count as u64, (length / stride).min(1000), "{file} holds {} rows and {count} were read", length / stride);
    found[..count].iter().map(|row| unsafe { row.assume_init_read() }).collect()
}

#[tokio::test]
async fn every_list_endpoint_reads_its_record_off_disk() {
    rows::<rust::user::list_user::UserListUser>("User").await;
    rows::<rust::care::list_shift::CareListShift>("Shift").await;
    rows::<rust::care::list_rota::CareListRota>("Rota").await;
    rows::<rust::care::list_whitelists::CareListWhitelists>("Whitelist").await;
    rows::<rust::care::assigned_to::AssignedTo>("AssignedTo").await;
    rows::<rust::chat::list_post::ChatListPost>("Post").await;
    rows::<rust::chat::list_reply::ChatListReply>("Reply").await;
    rows::<rust::music::list_asset::MusicListAsset>("Asset").await;
    rows::<rust::music::list_lyrics::MusicListLyrics>("Lyrics").await;
    rows::<rust::music::asset_links::AssetLink>("AssetLink").await;
    rows::<rust::geo::list_geo::GeoListGeo>("Geo").await;
}

#[tokio::test]
async fn geo_list_geo_decodes_the_postcodes_it_holds() {
    let geos = rows::<rust::geo::list_geo::GeoListGeo>("Geo").await;
    assert!(!geos.is_empty(), "the Geo file holds no rows");
    for geo in &geos {
        let postcode = String::from_utf8_lossy(&geo.id);
        let postcode = postcode.trim_end_matches('\0').trim().to_string();
        assert!(!postcode.is_empty(), "a row decodes to an empty postcode");
        assert_eq!(&geo.country, b"GB", "{postcode} is not GB");
        assert!(geo.lat > 49.0 && geo.lat < 61.0, "{postcode} has latitude {}", geo.lat);
        assert!(geo.long > -9.0 && geo.long < 2.0, "{postcode} has longitude {}", geo.long);
    }
}

#[test]
fn every_create_answers_with_its_whole_record() {
    assert_eq!(std::mem::size_of::<rust::chat::list_post::ChatListPost>(), 1152);
    assert_eq!(std::mem::size_of::<rust::chat::list_reply::ChatListReply>(), 1160);
    assert_eq!(std::mem::size_of::<rust::music::asset_links::AssetLink>(), 24);
    assert_eq!(std::mem::size_of::<rust::music::list_lyrics::MusicListLyrics>(), 2056);
    assert_eq!(std::mem::size_of::<rust::music::list_asset::MusicListAsset>(), 88);
    assert_eq!(std::mem::size_of::<rust::geo::list_geo::GeoListGeo>(), 32);
}

#[test]
fn every_body_a_handler_reads_is_the_size_the_app_sends() {
    assert_eq!(std::mem::size_of::<rust::chat::create_post::ChatCreatePost>(), 1120);
    assert_eq!(std::mem::size_of::<rust::chat::create_reply::ChatCreateReply>(), 1128);
    assert_eq!(std::mem::size_of::<rust::music::create_asset_link::MusicCreateAssetLink>(), 16);
    assert_eq!(std::mem::size_of::<rust::music::create_lyrics::MusicCreateLyrics>(), 2048);
    assert_eq!(std::mem::size_of::<rust::geo::get_geo::GeoGetGeo>(), 12);
}
