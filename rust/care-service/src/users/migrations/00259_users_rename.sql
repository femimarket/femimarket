BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'users' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.users_new
            MODIFY COLUMN created_by INT NOT NULL,
            MODIFY COLUMN updated_by INT NOT NULL,
            DROP COLUMN old_id,
            DROP COLUMN old_created_by,
            DROP COLUMN old_updated_by,
            DROP COLUMN old_company_id,
            ADD SYSTEM VERSIONING;
        DROP TABLE care.users;
        RENAME TABLE care.users_new TO care.users;
    END IF;
END;
