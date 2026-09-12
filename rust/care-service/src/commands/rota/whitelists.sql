SELECT id, staff_id, shift_id, reason, created_by, updated_by, created_at, updated_at
FROM care.whitelists
WHERE JSON_CONTAINS(:shift_ids, JSON_QUOTE(shift_id));
