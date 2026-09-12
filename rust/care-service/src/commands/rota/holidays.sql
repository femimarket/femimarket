SELECT id, staff_id, availability, is_on, reason, created_by, updated_by, created_at, updated_at
FROM care.holidays
WHERE JSON_CONTAINS(:staff_ids, JSON_QUOTE(staff_id))
    AND JSON_CONTAINS(:availabilities, JSON_QUOTE(availability));
