BEGIN NOT ATOMIC
    ALTER TABLE care.users DROP FOREIGN KEY IF EXISTS users_ibfk_1;
    ALTER TABLE care.users DROP FOREIGN KEY IF EXISTS users_ibfk_2;
    ALTER TABLE care.users CHANGE COLUMN IF EXISTS owner_id matrix_id INT NULL;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'users' AND COLUMN_NAME = 'matrix_id' AND NOT (DATA_TYPE = 'int' AND IS_NULLABLE = 'YES')) THEN
        ALTER TABLE care.users MODIFY COLUMN matrix_id INT NULL;
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'users' AND COLUMN_NAME = 'matrix_id') THEN
        ALTER TABLE care.users ADD CONSTRAINT users_matrix_id FOREIGN KEY IF NOT EXISTS users_matrix_id (matrix_id) REFERENCES matrix.users (id);
    END IF;
    ALTER TABLE care.users DROP FOREIGN KEY IF EXISTS users_creator_id;
    ALTER TABLE care.users DROP COLUMN IF EXISTS creator_id;
END;
