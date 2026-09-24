// a link states one fact: these two assets are connected. no direction, no
// role — what a connection MEANS is already said by each side's asset_type.
// one row per pair; traversal checks both columns.
#[repr(C)]
#[derive(Debug, Clone, Copy)]
pub struct AssetLink {
    pub id: u64,
    pub a_id: u64,
    pub b_id: u64,
}
