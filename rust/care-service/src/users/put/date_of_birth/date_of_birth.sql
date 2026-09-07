UPDATE care.users
SET date_of_birth = :date_of_birth, updated_by = :updated_by
WHERE id = :id;
