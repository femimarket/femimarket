SELECT id, service_user_id, parent_id, availability, shift_type, earliest_start, latest_start, ideal_start,
    permissioned_from, permissioned_to, duration_mins, max_late_mins, start_time, end_time,
    weight, max_early_leave_min, staffs_early_leave_count, gender, staff1_id, staff2_id,
    staffs_required, status, reason, created_by, updated_by, created_at, updated_at
FROM care.shifts
WHERE parent_id = :parent_id
    AND status IN ('Blueprint', 'Proposed')
    AND JSON_CONTAINS(:availabilities, JSON_QUOTE(availability));
