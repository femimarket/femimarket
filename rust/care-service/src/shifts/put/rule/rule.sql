UPDATE care.shifts
SET status = :status, shift_type = :shift_type, earliest_start = :earliest_start, latest_start = :latest_start, ideal_start = :ideal_start,
    permissioned_from = :permissioned_from, permissioned_to = :permissioned_to, duration_mins = :duration_mins,
    max_late_mins = :max_late_mins, start_time = :start_time, end_time = :end_time, weight = :weight,
    max_early_leave_min = :max_early_leave_min, staffs_early_leave_count = :staffs_early_leave_count,
    gender = :gender, staffs_required = :staffs_required, reason = :reason, updated_by = :updated_by
WHERE id = :id;
