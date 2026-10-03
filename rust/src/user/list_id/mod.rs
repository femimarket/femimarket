pub mod handle;
pub mod route;
#[repr(C, align(64))]
#[derive(Debug, Clone, Copy)]
pub struct UserListId {
    pub id: u64,
    pub kind: u16,
    _header_pad: [u8; 6],
    pub user_type: u8,
    pub password: [u8; 32],
    _password_pad: [u8; 7],
    /// the person document, a text file of 16 lines, one value per line, by position
    /// ```
    /// pub struct PersonDocument<'a> {
    ///     pub full_primary_name: &'a str,   // line 0
    ///     pub middle_names: &'a str,        // line 1
    ///     pub family_name: &'a str,         // line 2, the surname
    ///     pub display_name: &'a str,        // line 3, the preferred name
    ///     pub date_of_birth: &'a str,       // line 4, YYYY-MM-DD
    ///     pub gender: u8,                   // line 5, 0 unspecified, 1 male, 2 female, 3 other
    ///     pub nationality: &'a str,         // line 6
    ///     pub primary_email: &'a str,       // line 7
    ///     pub primary_phone: &'a str,       // line 8
    ///     pub address_line_1: &'a str,      // line 9
    ///     pub address_line_2: &'a str,      // line 10
    ///     pub city: &'a str,                // line 11, city or town
    ///     pub region: &'a str,              // line 12, state, province or region
    ///     pub postal_code: &'a str,         // line 13
    ///     pub country_code: &'a str,        // line 14
    ///     pub codename: &'a str,            // line 15, names the person without pii
    /// }
    /// ```
    pub asset_id: u64,
}
impl UserListId {
    pub const USER_TYPE_SERVICE_USER: u8 = 0;
    pub const USER_TYPE_STAFF: u8 = 1;
    pub const USER_TYPE_CANDIDATE: u8 = 2;
    pub const USER_TYPE_MANAGEMENT: u8 = 3;
    pub const USER_TYPE_COMPANY: u8 = 4;
    pub const USER_TYPE_BOT: u8 = 5;
    pub const MASK_USER_TYPE_SERVICE_USER: u8 = 1 << Self::USER_TYPE_SERVICE_USER;
    pub const MASK_USER_TYPE_STAFF: u8 = 1 << Self::USER_TYPE_STAFF;
    pub const MASK_USER_TYPE_CANDIDATE: u8 = 1 << Self::USER_TYPE_CANDIDATE;
    pub const MASK_USER_TYPE_MANAGEMENT: u8 = 1 << Self::USER_TYPE_MANAGEMENT;
    pub const MASK_USER_TYPE_COMPANY: u8 = 1 << Self::USER_TYPE_COMPANY;
    pub const MASK_USER_TYPE_BOT: u8 = 1 << Self::USER_TYPE_BOT;
    pub const OP_NONE: u8 = 0;
    pub const OP_EQ: u8 = 1;
    pub const OP_GT: u8 = 2;
    pub const OP_GTE: u8 = 3;
    pub const OP_LT: u8 = 4;
    pub const OP_LTE: u8 = 5;
    pub const FIELD_ID: u32 = 0;
    pub const FIELD_USER_TYPE: u32 = 1;
    pub const FIELD_PASSWORD: u32 = 2;
    pub const FIELD_ASSET_ID: u32 = 3;
    pub fn passes<T: PartialOrd>(ops: u64, field: u32, actual: T, wanted: T) -> bool {
        match ((ops >> (3 * field)) & 7) as u8 {
            Self::OP_NONE => true,
            Self::OP_EQ => actual == wanted,
            _ if field == Self::FIELD_PASSWORD => false,
            Self::OP_GT => actual > wanted,
            Self::OP_GTE => actual >= wanted,
            Self::OP_LT => actual < wanted,
            Self::OP_LTE => actual <= wanted,
            _ => false,
        }
    }
    pub fn passes_filter(&self, wanted: &Self, ops: u64) -> bool {
        Self::passes(ops, Self::FIELD_ID, self.id, wanted.id)
            && Self::passes(ops, Self::FIELD_USER_TYPE, self.user_type, wanted.user_type)
            && Self::passes(ops, Self::FIELD_PASSWORD, self.password, wanted.password)
            && Self::passes(ops, Self::FIELD_ASSET_ID, self.asset_id, wanted.asset_id)
    }
    pub fn list_id(&mut self) {
        self.password = [0; 32];
    }
    pub const DISPLAY_NAME_BYTES: usize = 256;
    pub async fn display_name(
        db_service: &impl crate::db_service::DbService,
        media_dir: &str,
        user_id: u64,
        name: &mut [u8; Self::DISPLAY_NAME_BYTES],
    ) -> Result<usize, &'static str> {
        let id_length = {
            let mut unwritten = &mut name[..];
            std::io::Write::write_fmt(&mut unwritten, format_args!("{user_id}"))
                .map_err(|_| "the user id is longer than 256 digits")?;
            Self::DISPLAY_NAME_BYTES - unwritten.len()
        };
        let user_list_id = match db_service.id::<UserListId>(user_id).await? {
            Some(
                user_list_id,
            ) if user_list_id.kind
                == u16::from(crate::user::list_id::KIND_USER_LIST_ID) => user_list_id,
            _ => return Ok(id_length),
        };
        if user_list_id.asset_id == 0 {
            return Ok(id_length);
        }
        let person_document_file = match db_service
            .id::<crate::asset::list_file::AssetListFile>(user_list_id.asset_id)
            .await?
        {
            Some(
                file,
            ) if file.kind == u16::from(crate::asset::list_file::KIND_ASSET_LIST_FILE)
                && file.asset_type
                    == crate::asset::list_file::AssetListFile::ASSET_TYPE_TEXT => file,
            _ => return Err("a person document is not a text file"),
        };
        let mut file_name_bytes = [0u8; 24];
        let file_name = person_document_file.file_name(&mut file_name_bytes)?;
        let mut path_bytes = [0u8; 512];
        let path_length = {
            let mut unwritten = &mut path_bytes[..];
            std::io::Write::write_fmt(
                    &mut unwritten,
                    format_args!("{media_dir}/{file_name}"),
                )
                .map_err(|_| "the person document path is longer than 512 bytes")?;
            512 - unwritten.len()
        };
        let path = std::str::from_utf8(&path_bytes[..path_length])
            .map_err(|_| "the person document path is not utf-8")?;
        let mut file = tokio::fs::File::open(path)
            .await
            .map_err(|error| {
                tracing::Span::current()
                    .record("message", tracing::field::display(&error));
                "the person document could not be opened"
            })?;
        let mut document = [0u8; Self::DISPLAY_NAME_BYTES];
        let mut length = 0;
        while document[..length].iter().filter(|byte| **byte == b'\n').count() < 4 {
            if length == Self::DISPLAY_NAME_BYTES {
                return Err(
                    "lines 0 to 3 of a person document are longer than 256 bytes",
                );
            }
            let read = tokio::io::AsyncReadExt::read(&mut file, &mut document[length..])
                .await
                .map_err(|error| {
                    tracing::Span::current()
                        .record("message", tracing::field::display(&error));
                    "the person document could not be read"
                })?;
            if read == 0 {
                return Err("a person document has fewer than 4 lines");
            }
            length += read;
        }
        let display_name = document[..length]
            .split(|byte| *byte == b'\n')
            .nth(3)
            .ok_or("a person document has fewer than 4 lines")?
            .trim_ascii();
        if display_name.is_empty() {
            return Ok(id_length);
        }
        name[..display_name.len()].copy_from_slice(display_name);
        Ok(display_name.len())
    }
    pub fn post_list_id(&mut self) {}
    pub fn put_list_id(&mut self) {}
    pub fn patch_list_id_user_type(&mut self) {}
    pub fn patch_list_id_password(&mut self) {}
    pub fn patch_list_id_asset_id(&mut self) {}
}
pub const KIND_USER_LIST_ID: u8 = 18;
