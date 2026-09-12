SELECT id, staff1_id, staff2_id, reason, created_by, updated_by, created_at, updated_at
FROM care.bans
WHERE JSON_CONTAINS(:staff_ids, JSON_QUOTE(staff1_id))
    AND JSON_CONTAINS(:staff_ids, JSON_QUOTE(staff2_id));
