use crate::file::FileDbService;

pub struct Database {
    pub _64: FileDbService,
}

impl Database {
    pub async fn init(base_dir: &str) -> Result<Self, std::io::Error> {
        Ok(Self {
            _64: FileDbService::new(&format!("{}/{}", base_dir, "64"), 64).await?,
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
        &self._64
    }

    pub fn chat_list_body(&self) -> &FileDbService {
        &self._64
    }

    pub fn chat_list_reply(&self) -> &FileDbService {
        &self._64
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
        &self._64
    }

    pub fn music_list_line(&self) -> &FileDbService {
        &self._64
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
