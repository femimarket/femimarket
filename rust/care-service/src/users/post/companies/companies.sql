INSERT INTO care.users (user_type, first_name, last_name, matrix_id, created_by, updated_by, company_id, reason)
VALUES ('Company', :first_name, NULL, NULL, :created_by, :created_by, NULL, :reason)
RETURNING *;
