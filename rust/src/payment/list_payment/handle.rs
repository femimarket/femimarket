use crate::db_service::DbService;
use crate::id_service::IdService;
use crate::payment::list_payment::{PaymentListPayment, KIND_PAYMENT_LIST_PAYMENT};
pub(crate) async fn list_payment(
    db_service: &impl DbService,
    wanted: &PaymentListPayment,
    ops: u64,
    found: &mut [std::mem::MaybeUninit<PaymentListPayment>; 1000],
) -> Result<usize, &'static str> {
    let count = db_service
        .filter1000(
            KIND_PAYMENT_LIST_PAYMENT,
            |payment_list_payment: &PaymentListPayment| {
                payment_list_payment.passes_filter(wanted, ops)
            },
            found,
        )
        .await?;
    found[..count]
        .iter_mut()
        .for_each(|payment_list_payment| {
            unsafe { payment_list_payment.assume_init_mut() }.list_payment()
        });
    Ok(count)
}
pub(crate) async fn post_list_payment(
    db_service: &(impl DbService + IdService),
    body: PaymentListPayment,
) -> Result<PaymentListPayment, &'static str> {
    let next_id = db_service.next_id().await;
    let mut payment_list_payment = body;
    payment_list_payment.id = next_id.id();
    payment_list_payment.kind = u16::from(KIND_PAYMENT_LIST_PAYMENT);
    db_service
        .create_with_id(unsafe {
            std::slice::from_raw_parts(
                (&payment_list_payment as *const PaymentListPayment) as *const u8,
                std::mem::size_of::<PaymentListPayment>(),
            )
        })
        .await?;
    next_id.commit();
    payment_list_payment.post_list_payment();
    Ok(payment_list_payment)
}
pub(crate) async fn put_list_payment(
    db_service: &impl DbService,
    body: PaymentListPayment,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<PaymentListPayment>(body.id).await? {
        Some(_) => {
            let mut payment_list_payment = body;
            payment_list_payment.kind = u16::from(KIND_PAYMENT_LIST_PAYMENT);
            payment_list_payment.put_list_payment();
            db_service
                .update_with_id(
                    payment_list_payment.id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&payment_list_payment as *const PaymentListPayment)
                                as *const u8,
                            std::mem::size_of::<PaymentListPayment>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_payment_user_id(
    db_service: &impl DbService,
    id: u64,
    user_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<PaymentListPayment>(id).await? {
        Some(mut payment_list_payment) => {
            payment_list_payment.user_id = user_id;
            payment_list_payment.patch_list_payment_user_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&payment_list_payment as *const PaymentListPayment)
                                as *const u8,
                            std::mem::size_of::<PaymentListPayment>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_payment_b_id(
    db_service: &impl DbService,
    id: u64,
    b_id: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<PaymentListPayment>(id).await? {
        Some(mut payment_list_payment) => {
            payment_list_payment.b_id = b_id;
            payment_list_payment.patch_list_payment_b_id();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&payment_list_payment as *const PaymentListPayment)
                                as *const u8,
                            std::mem::size_of::<PaymentListPayment>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_payment_pence(
    db_service: &impl DbService,
    id: u64,
    pence: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<PaymentListPayment>(id).await? {
        Some(mut payment_list_payment) => {
            payment_list_payment.pence = pence;
            payment_list_payment.patch_list_payment_pence();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&payment_list_payment as *const PaymentListPayment)
                                as *const u8,
                            std::mem::size_of::<PaymentListPayment>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_payment_timestamp(
    db_service: &impl DbService,
    id: u64,
    timestamp: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<PaymentListPayment>(id).await? {
        Some(mut payment_list_payment) => {
            payment_list_payment.timestamp = timestamp;
            payment_list_payment.patch_list_payment_timestamp();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&payment_list_payment as *const PaymentListPayment)
                                as *const u8,
                            std::mem::size_of::<PaymentListPayment>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
pub(crate) async fn patch_list_payment_until(
    db_service: &impl DbService,
    id: u64,
    until: u64,
) -> Result<Option<()>, &'static str> {
    match db_service.id::<PaymentListPayment>(id).await? {
        Some(mut payment_list_payment) => {
            payment_list_payment.until = until;
            payment_list_payment.patch_list_payment_until();
            db_service
                .update_with_id(
                    id,
                    unsafe {
                        std::slice::from_raw_parts(
                            (&payment_list_payment as *const PaymentListPayment)
                                as *const u8,
                            std::mem::size_of::<PaymentListPayment>(),
                        )
                    },
                )
                .await?;
            Ok(Some(()))
        }
        None => Ok(None),
    }
}
