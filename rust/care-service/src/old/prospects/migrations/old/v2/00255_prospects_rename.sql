BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'prospects' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.prospects_new
            MODIFY COLUMN user_id INT NOT NULL,
            DROP COLUMN old_user_id;
        DROP TABLE care.prospects;
        RENAME TABLE care.prospects_new TO care.prospects;
    END IF;
END;
