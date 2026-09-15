BEGIN NOT ATOMIC
    ALTER TABLE care.users ADD COLUMN IF NOT EXISTS created_by VARCHAR(255) NOT NULL;
    ALTER TABLE care.users ADD COLUMN IF NOT EXISTS updated_by VARCHAR(255) NOT NULL;
    UPDATE care.users SET created_by = id WHERE created_by = '';
    UPDATE care.users SET updated_by = id WHERE updated_by = '';
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'users' AND COLUMN_NAME = 'created_by') THEN
        ALTER TABLE care.users ADD CONSTRAINT users_created_by FOREIGN KEY IF NOT EXISTS users_created_by (created_by) REFERENCES care.users (id);
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'users' AND COLUMN_NAME = 'updated_by') THEN
        ALTER TABLE care.users ADD CONSTRAINT users_updated_by FOREIGN KEY IF NOT EXISTS users_updated_by (updated_by) REFERENCES care.users (id);
    END IF;
    ALTER TABLE care.users DROP FOREIGN KEY IF EXISTS users_parent_id;
    ALTER TABLE care.users DROP COLUMN IF EXISTS parent_id;
END;
