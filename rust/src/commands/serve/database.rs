use crate::file::FileDbService;

pub struct Database {
    pub _64: FileDbService,
    pub _1160: FileDbService,
    pub _1168: FileDbService,
    pub _2064: FileDbService,
    pub _304: FileDbService,
}

impl Database {
    pub async fn init(base_dir: &str) -> Result<Self, std::io::Error> {
        Ok(Self {
            _64: FileDbService::new(&format!("{}/{}", base_dir, "64"), 64).await?,
            _1160: FileDbService::new(&format!("{}/{}", base_dir, "1160"), 1160).await?,
            _1168: FileDbService::new(&format!("{}/{}", base_dir, "1168"), 1168).await?,
            _2064: FileDbService::new(&format!("{}/{}", base_dir, "2064"), 2064).await?,
            _304: FileDbService::new(&format!("{}/{}", base_dir, "304"), 304).await?,
        })
    }

    pub fn care_list_rota(&self) -> &FileDbService {
        &self._64
    }

    pub fn care_list_whitelist(&self) -> &FileDbService {
        &self._64
    }

    pub fn care_list_holiday(&self) -> &FileDbService {
        &self._64
    }

    pub fn care_list_shift(&self) -> &FileDbService {
        &self._64
    }

    pub fn care_list_weight(&self) -> &FileDbService {
        &self._64
    }

    pub fn care_list_rota_shift(&self) -> &FileDbService {
        &self._64
    }

    pub fn chat_list_post(&self) -> &FileDbService {
        &self._1160
    }

    pub fn chat_list_reply(&self) -> &FileDbService {
        &self._1168
    }

    pub fn geo_list_geo(&self) -> &FileDbService {
        &self._64
    }

    pub fn music_list_asset(&self) -> &FileDbService {
        &self._64
    }

    pub fn music_list_asset_link(&self) -> &FileDbService {
        &self._64
    }

    pub fn music_list_lyrics(&self) -> &FileDbService {
        &self._2064
    }

    pub fn user_list_user(&self) -> &FileDbService {
        &self._304
    }

    pub fn user_list_org(&self) -> &FileDbService {
        &self._64
    }

    pub fn user_list_id(&self) -> &FileDbService {
        &self._64
    }

    pub fn user_list_org_link(&self) -> &FileDbService {
        &self._64
    }

    pub fn user_list_personal(&self) -> &FileDbService {
        &self._64
    }

    pub fn user_list_cred(&self) -> &FileDbService {
        &self._64
    }

    pub fn user_list_meta(&self) -> &FileDbService {
        &self._64
    }

    pub fn user_list_address(&self) -> &FileDbService {
        &self._64
    }

    pub fn history_log(&self) -> &FileDbService {
        &self._64
    }

}
