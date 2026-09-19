BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'user' AND TABLE_NAME = 'users' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE user.users_new
            MODIFY COLUMN created_by INT NOT NULL,
            MODIFY COLUMN updated_by INT NOT NULL,
            DROP COLUMN old_id,
            DROP COLUMN old_created_by,
            DROP COLUMN old_updated_by,
            DROP COLUMN old_company_id,
            ADD SYSTEM VERSIONING;
        DROP TABLE user.users;
        RENAME TABLE user.users_new TO user.users;
    END IF;
END;
