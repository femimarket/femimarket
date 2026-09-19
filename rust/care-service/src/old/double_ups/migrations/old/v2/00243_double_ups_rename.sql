BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'double_ups' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.double_ups_new
            MODIFY COLUMN user_id INT NOT NULL,
            DROP COLUMN old_user_id;
        DROP TABLE care.double_ups;
        RENAME TABLE care.double_ups_new TO care.double_ups;
    END IF;
END;
