INSERT INTO care.users (id, user_type, first_name, last_name, matrix_id, created_by, updated_by)
VALUES (UUID(), 'ServiceUser', :first_name, :last_name, NULL, :created_by, :created_by)
RETURNING id, user_type, first_name, last_name, matrix_id, created_by, updated_by, created_at, updated_at;
