ALTER TABLE care.users DROP FOREIGN KEY IF EXISTS users_ibfk_1;
ALTER TABLE care.users DROP FOREIGN KEY IF EXISTS users_ibfk_2;
ALTER TABLE care.users CHANGE COLUMN IF EXISTS owner_id matrix_id INT NULL;
ALTER TABLE care.users MODIFY COLUMN matrix_id INT NULL;
ALTER TABLE care.users ADD CONSTRAINT users_matrix_id FOREIGN KEY IF NOT EXISTS users_matrix_id (matrix_id) REFERENCES matrix.users (id);
ALTER TABLE care.users DROP FOREIGN KEY IF EXISTS users_creator_id;
ALTER TABLE care.users DROP COLUMN IF EXISTS creator_id;
