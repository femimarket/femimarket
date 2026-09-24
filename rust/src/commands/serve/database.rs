use crate::file::FileDbService;

pub struct Database {
    pub _184: FileDbService,
    pub _80: FileDbService,
    pub _104: FileDbService,
    pub _96: FileDbService,
    pub _136: FileDbService,
    pub _56: FileDbService,
    pub _1160: FileDbService,
    pub _1168: FileDbService,
    pub _40: FileDbService,
    pub _2064: FileDbService,
    pub _32: FileDbService,
    pub _304: FileDbService,
}

impl Database {
    pub async fn init(base_dir: &str) -> Result<Self, std::io::Error> {
        Ok(Self {
            _184: FileDbService::new(&format!("{}/{}", base_dir, "184"), 184).await?,
            _80: FileDbService::new(&format!("{}/{}", base_dir, "80"), 80).await?,
            _104: FileDbService::new(&format!("{}/{}", base_dir, "104"), 104).await?,
            _96: FileDbService::new(&format!("{}/{}", base_dir, "96"), 96).await?,
            _136: FileDbService::new(&format!("{}/{}", base_dir, "136"), 136).await?,
            _56: FileDbService::new(&format!("{}/{}", base_dir, "56"), 56).await?,
            _1160: FileDbService::new(&format!("{}/{}", base_dir, "1160"), 1160).await?,
            _1168: FileDbService::new(&format!("{}/{}", base_dir, "1168"), 1168).await?,
            _40: FileDbService::new(&format!("{}/{}", base_dir, "40"), 40).await?,
            _2064: FileDbService::new(&format!("{}/{}", base_dir, "2064"), 2064).await?,
            _32: FileDbService::new(&format!("{}/{}", base_dir, "32"), 32).await?,
            _304: FileDbService::new(&format!("{}/{}", base_dir, "304"), 304).await?,
        })
    }

    pub fn care_list_shift(&self) -> &FileDbService {
        &self._184
    }

    pub fn care_list_rota(&self) -> &FileDbService {
        &self._80
    }

    pub fn care_list_whitelist(&self) -> &FileDbService {
        &self._104
    }

    pub fn care_list_holiday(&self) -> &FileDbService {
        &self._96
    }

    pub fn care_list_weight(&self) -> &FileDbService {
        &self._136
    }

    pub fn care_list_assigned_to(&self) -> &FileDbService {
        &self._56
    }

    pub fn chat_list_post(&self) -> &FileDbService {
        &self._1160
    }

    pub fn chat_list_reply(&self) -> &FileDbService {
        &self._1168
    }

    pub fn geo_list_geo(&self) -> &FileDbService {
        &self._40
    }

    pub fn music_list_asset(&self) -> &FileDbService {
        &self._96
    }

    pub fn music_list_lyrics(&self) -> &FileDbService {
        &self._2064
    }

    pub fn music_list_asset_link(&self) -> &FileDbService {
        &self._32
    }

    pub fn user_list_user(&self) -> &FileDbService {
        &self._304
    }

}
