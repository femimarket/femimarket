use crate::db_service::file::FileDbService;

pub struct Database {
    pub users: FileDbService,
    pub shifts: FileDbService,
    pub assignments: FileDbService,
    pub rotas: FileDbService,
    pub whitelists: FileDbService,
    pub bans: FileDbService,
    pub holidays: FileDbService,
    pub weights: FileDbService,
    pub posts: FileDbService,
    pub replies: FileDbService,
    pub assets: FileDbService,
    pub asset_links: FileDbService,
    pub lyrics: FileDbService,
}

impl Database {
    pub async fn init(base_dir: &str) -> Result<Self, std::io::Error> {
        Ok(Self {
            users: FileDbService::new(&format!("{}/{}", base_dir, stringify!(User))).await?,
            shifts: FileDbService::new(&format!("{}/{}", base_dir, stringify!(Shift))).await?,
            assignments: FileDbService::new(&format!("{}/{}", base_dir, stringify!(AssignedTo))).await?,
            rotas: FileDbService::new(&format!("{}/{}", base_dir, stringify!(Rota))).await?,
            whitelists: FileDbService::new(&format!("{}/{}", base_dir, stringify!(Whitelist))).await?,
            bans: FileDbService::new(&format!("{}/{}", base_dir, stringify!(Ban))).await?,
            holidays: FileDbService::new(&format!("{}/{}", base_dir, stringify!(Holiday))).await?,
            weights: FileDbService::new(&format!("{}/{}", base_dir, stringify!(Weight))).await?,
            posts: FileDbService::new(&format!("{}/{}", base_dir, stringify!(Post))).await?,
            replies: FileDbService::new(&format!("{}/{}", base_dir, stringify!(Reply))).await?,
            assets: FileDbService::new(&format!("{}/{}", base_dir, stringify!(Asset))).await?,
            asset_links: FileDbService::new(&format!("{}/{}", base_dir, stringify!(AssetLink))).await?,
            lyrics: FileDbService::new(&format!("{}/{}", base_dir, stringify!(Lyrics))).await?,
        })
    }
}
