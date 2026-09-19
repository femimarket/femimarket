// a link states one fact: these two assets are connected. no direction, no
// role — what a connection MEANS is already said by each side's asset_type.
// one row per pair; traversal checks both columns.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize, utoipa::ToSchema)]
pub struct AssetLink {
    pub id: i64,
    pub a_id: i64,
    pub b_id: i64,
}
