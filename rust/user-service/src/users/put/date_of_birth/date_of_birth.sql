UPDATE user.users
SET date_of_birth = :date_of_birth, reason = :reason, updated_by = :updated_by
WHERE id = :id;
