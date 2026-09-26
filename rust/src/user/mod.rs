//! Every person the system knows - usertype says which kind:
//! ServiceUser or CareWorker.

pub mod list_address;
pub mod list_id;
pub mod list_meta;
pub mod list_org;
pub mod list_org_link;
pub mod list_personal;
pub mod route;
pub mod middleware;

use crate::commands::serve::SecurityAddon;

#[derive(utoipa::OpenApi)]
#[openapi(
    info(title = "user-service"),
    servers((url = "https://femi.market/api/user")),
    paths(
        crate::user::list_address::route::list_address,
        crate::user::list_address::route::post_list_address,
        crate::user::list_address::route::put_list_address,
        crate::user::list_address::route::patch_list_address_user_id,
        crate::user::list_address::route::patch_list_address_address1,
        crate::user::list_address::route::patch_list_address_address2,
        crate::user::list_address::route::patch_list_address_town,
        crate::user::list_address::route::patch_list_address_postcode,
        crate::user::list_address::route::patch_list_address_country,
        crate::user::list_id::route::list_id,
        crate::user::list_id::route::post_list_id,
        crate::user::list_id::route::put_list_id,
        crate::user::list_id::route::patch_list_id_user_type,
        crate::user::list_id::route::patch_list_id_password,
        crate::user::list_meta::route::list_meta,
        crate::user::list_meta::route::post_list_meta,
        crate::user::list_meta::route::put_list_meta,
        crate::user::list_meta::route::patch_list_meta_user_id,
        crate::user::list_meta::route::patch_list_meta_availability,
        crate::user::list_meta::route::patch_list_meta_break_mins,
        crate::user::list_meta::route::patch_list_meta_break_required_after_mins,
        crate::user::list_meta::route::patch_list_meta_transport,
        crate::user::list_meta::route::patch_list_meta_distinct_staff_per_day,
        crate::user::list_meta::route::patch_list_meta_staff_call_per_day,
        crate::user::list_meta::route::patch_list_meta_username,
        crate::user::list_org::route::list_org,
        crate::user::list_org::route::post_list_org,
        crate::user::list_org::route::put_list_org,
        crate::user::list_org::route::patch_list_org_name,
        crate::user::list_org_link::route::list_org_link,
        crate::user::list_org_link::route::post_list_org_link,
        crate::user::list_org_link::route::put_list_org_link,
        crate::user::list_org_link::route::patch_list_org_link_org_id,
        crate::user::list_org_link::route::patch_list_org_link_b_id,
        crate::user::list_org_link::route::patch_list_org_link_b_kind,
        crate::user::list_personal::route::list_personal,
        crate::user::list_personal::route::post_list_personal,
        crate::user::list_personal::route::put_list_personal,
        crate::user::list_personal::route::patch_list_personal_user_id,
        crate::user::list_personal::route::patch_list_personal_date_of_birth,
        crate::user::list_personal::route::patch_list_personal_gender,
        crate::user::list_personal::route::patch_list_personal_first_name,
        crate::user::list_personal::route::patch_list_personal_last_name,
        crate::user::list_user::route::list_user,
        crate::user::list_user::route::post_list_user,
        crate::user::list_user::route::put_list_user,
        crate::user::list_user::route::patch_list_user_company_id,
        crate::user::list_user::route::patch_list_user_user_type,
    ),
    modifiers(&SecurityAddon),
)]
pub struct ApiDoc;
