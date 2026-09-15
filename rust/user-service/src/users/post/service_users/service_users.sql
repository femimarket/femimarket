INSERT INTO user.users (user_type, first_name, last_name, created_by, updated_by, company_id, reason, username, password)
VALUES ('ServiceUser', :first_name, :last_name, :created_by, :created_by, :company_id, 'service user created', :username, :password)
RETURNING *;
