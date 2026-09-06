SELECT id, user_type, first_name, last_name, matrix_id, created_by, updated_by, created_at, updated_at
FROM care.users
WHERE user_type = 'ServiceUser';
