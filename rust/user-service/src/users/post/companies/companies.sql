INSERT INTO user.users (user_type, first_name, last_name, created_by, updated_by, company_id, reason, username, password)
VALUES ('Company', :first_name, NULL, :created_by, :created_by, NULL, :reason, :username, :password)
RETURNING *;
