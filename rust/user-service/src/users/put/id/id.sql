UPDATE user.users
SET user_type = :user_type, first_name = :first_name, last_name = :last_name, reason = :reason, updated_by = :updated_by
WHERE id = :id;
