UPDATE care.shifts
SET status = :status, reason = :reason, updated_by = :updated_by
WHERE id = :id;
