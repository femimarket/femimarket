BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'preferences' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.preferences_new
            MODIFY COLUMN user_id INT NOT NULL,
            DROP COLUMN old_user_id;
        DROP TABLE care.preferences;
        RENAME TABLE care.preferences_new TO care.preferences;
    END IF;
END;
