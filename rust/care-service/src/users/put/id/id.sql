UPDATE care.users
SET user_type = :user_type, first_name = :first_name, last_name = :last_name, updated_by = :updated_by
WHERE id = :id;
