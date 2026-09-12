use mysql_async::prelude::*;
use mysql_async::{params, Pool};

use crate::shifts::put::rule::ShiftPutRule;
use crate::shifts::Shift;

pub(crate) async fn rule(pool: &Pool, id: String, updated_by: String, body: ShiftPutRule) -> Result<Option<Shift>, mysql_async::Error> {
    let mut conn = pool.get_conn().await?;
    conn.exec_drop(
        include_str!("rule.sql"),
        params! {
            "status" => body.status,
            "shift_type" => body.shift_type,
            "earliest_start" => body.earliest_start,
            "latest_start" => body.latest_start,
            "ideal_start" => body.ideal_start,
            "permissioned_from" => body.permissioned_from,
            "permissioned_to" => body.permissioned_to,
            "duration_mins" => body.duration_mins,
            "max_late_mins" => body.max_late_mins,
            "start_time" => body.start_time,
            "end_time" => body.end_time,
            "weight" => body.weight,
            "max_early_leave_min" => body.max_early_leave_min,
            "staffs_early_leave_count" => body.staffs_early_leave_count,
            "gender" => body.gender,
            "staffs_required" => body.staffs_required,
            "reason" => body.reason,
            "updated_by" => updated_by,
            "id" => &id,
        },
    )
    .await?;
    crate::shifts::get::id::handle::id(pool, &id).await
}
