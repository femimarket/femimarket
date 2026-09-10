SELECT id, staff_id, availability, is_on, reason, created_by, updated_by, created_at, updated_at
FROM care.holidays
WHERE is_on AND availability LIKE CONCAT(:day, '%');
