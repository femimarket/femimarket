use crate::file::FileDbService;

pub struct Database {
    pub list_shift: FileDbService,
    pub list_rota: FileDbService,
    pub list_whitelist: FileDbService,
    pub list_holiday: FileDbService,
    pub list_weight: FileDbService,
    pub list_assigned_to: FileDbService,
    pub list_post: FileDbService,
    pub list_reply: FileDbService,
    pub list_geo: FileDbService,
    pub list_asset: FileDbService,
    pub list_lyrics: FileDbService,
    pub list_asset_link: FileDbService,
    pub list_user: FileDbService,
}

impl Database {
    pub async fn init(base_dir: &str) -> Result<Self, std::io::Error> {
        Ok(Self {
            list_shift: FileDbService::new::<crate::care::list_shift::CareListShift>(&format!("{}/{}", base_dir, "8-8-8-8-1-1-4-4-4-4-4-4-4-4-4-4-4-4-1-8-8-4-1-32-8-8-8-8"), 1).await?,
            list_rota: FileDbService::new::<crate::care::list_rota::CareListRota>(&format!("{}/{}", base_dir, "8-8-8-32-8-8"), 2).await?,
            list_whitelist: FileDbService::new::<crate::care::list_whitelist::CareListWhitelist>(&format!("{}/{}", base_dir, "8-8-8-1-32-8-8-8-8"), 3).await?,
            list_holiday: FileDbService::new::<crate::care::list_holiday::CareListHoliday>(&format!("{}/{}", base_dir, "8-8-1-1-32-8-8-8-8"), 10).await?,
            list_weight: FileDbService::new::<crate::care::list_weight::CareListWeight>(&format!("{}/{}", base_dir, "8-4-4-4-4-4-4-4-4-4-8-4-4-4-32-8-8-8-8"), 11).await?,
            list_assigned_to: FileDbService::new::<crate::care::list_assigned_to::CareListAssignedTo>(&format!("{}/{}", base_dir, "8-8-8-8-4-4-1"), 4).await?,
            list_post: FileDbService::new::<crate::chat::list_post::ChatListPost>(&format!("{}/{}", base_dir, "8-8-1120-8-8"), 5).await?,
            list_reply: FileDbService::new::<crate::chat::list_reply::ChatListReply>(&format!("{}/{}", base_dir, "8-8-8-1120-8-8"), 6).await?,
            list_geo: FileDbService::new::<crate::geo::list_geo::GeoListGeo>(&format!("{}/{}", base_dir, "2-10-8-8"), 7).await?,
            list_asset: FileDbService::new::<crate::music::list_asset::MusicListAsset>(&format!("{}/{}", base_dir, "8-8-64-1"), 8).await?,
            list_lyrics: FileDbService::new::<crate::music::list_lyrics::MusicListLyrics>(&format!("{}/{}", base_dir, "8-2048"), 9).await?,
            list_asset_link: FileDbService::new::<crate::music::list_asset_link::MusicListAssetLink>(&format!("{}/{}", base_dir, "8-8-8"), 12).await?,
            list_user: FileDbService::new::<crate::user::list_user::UserListUser>(&format!("{}/{}", base_dir, "8-8-1-16-16-4-32-32-8-8-2-8-1-1-1-1-1-1-1-1-1-1-1-1-1-1-1-1-1-1-1-1-1-1-1-1-1-1-1-1-1-1-1-1-1-1-1-4-4-4-4-1-1-32-8-8-8-8-16-32"), 10).await?,
        })
    }
}
