SELECT *
FROM care.users
WHERE :matrix_id IS NULL OR matrix_id = :matrix_id;
