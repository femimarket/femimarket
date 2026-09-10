INSERT INTO care.users (user_type, first_name, last_name, matrix_id, created_by, updated_by, company_id, reason)
VALUES ('ServiceUser', :first_name, :last_name, NULL, :created_by, :created_by, :company_id, 'service user created')
RETURNING *;
