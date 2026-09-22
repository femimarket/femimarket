UPDATE care.shifts
SET staff1_id = :staff1_id, staff2_id = :staff2_id, start_time = :start_time, end_time = :end_time,
    status = 'Proposed', updated_by = :updated_by, reason = :reason
WHERE id = :id;
