use axum::http::StatusCode;
use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::care::list_rota::CareListRota;
use crate::care::list_shift::CareListShift;
use crate::care::validate_rota::CareValidateRotaDto;
pub(crate) async fn validate_rota(
    db_service: &(impl DbService + IdService),
    user_id: u64,
    body: &[u8],
) -> Result<Vec<u8>, (StatusCode, &'static str)> {
    if body.len() < 128 || body.len() % 64 != 0 {
        return Err((
            StatusCode::BAD_REQUEST,
            "PAYLOAD_SIZE_MISMATCH: Expected contiguous non-zero 64-byte stride",
        ));
    }
    let care_validate_rota_dto: CareValidateRotaDto = unsafe {
        std::ptr::read_unaligned(body.as_ptr() as *const CareValidateRotaDto)
    };
    if care_validate_rota_dto.save != CareValidateRotaDto::SAVE_FALSE
        && care_validate_rota_dto.save != CareValidateRotaDto::SAVE_TRUE
    {
        return Err((
            StatusCode::UNPROCESSABLE_ENTITY,
            "INVALID_SAVE: save must be 0 (SAVE_FALSE) or 1 (SAVE_TRUE)",
        ));
    }
    let body = &body[64..];
    let len = body.len();
    if len > CareValidateRotaDto::MAX_BYTES {
        return Err((
            StatusCode::PAYLOAD_TOO_LARGE,
            "PAYLOAD_TOO_LARGE: Exceeds 3,500 shift upper bound (224KB)",
        ));
    }
    for stride in body.chunks_exact(64) {
        let shift: CareListShift = unsafe {
            std::ptr::read_unaligned(stride.as_ptr() as *const CareListShift)
        };
        if shift.start_time >= shift.end_time {
            return Err((
                StatusCode::UNPROCESSABLE_ENTITY,
                "INVALID_SHIFT_TIME: start_time must be strictly before end_time",
            ));
        }
        if shift.status != CareListShift::STATUS_FALSE
            && shift.status != CareListShift::STATUS_TRUE
        {
            return Err((
                StatusCode::UNPROCESSABLE_ENTITY,
                "INVALID_SHIFT_STATUS: status must be 0 (STATUS_FALSE) or 1 (STATUS_TRUE)",
            ));
        }
    }
    let mut found: [std::mem::MaybeUninit<
        CareListShift,
    >; CareValidateRotaDto::MAX_BYTES / 64] = unsafe {
        std::mem::MaybeUninit::uninit().assume_init()
    };
    unsafe {
        std::ptr::copy_nonoverlapping(body.as_ptr(), found.as_mut_ptr() as *mut u8, len)
    };
    match crate::commands::validate_rota::command(
            db_service,
            user_id,
            care_validate_rota_dto.save,
            unsafe {
                std::slice::from_raw_parts(
                    found.as_ptr() as *const CareListShift,
                    len / 64,
                )
            },
        )
        .await
    {
        Ok(Some(care_list_rota)) => {
            Ok(
                unsafe {
                    std::slice::from_raw_parts(
                        (&care_list_rota as *const CareListRota) as *const u8,
                        std::mem::size_of::<CareListRota>(),
                    )
                }
                    .to_vec(),
            )
        }
        Ok(None) => Ok(Vec::new()),
        Err(error) => Err((StatusCode::UNPROCESSABLE_ENTITY, error)),
    }
}
