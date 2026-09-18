BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'supervisions' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.supervisions_new
            MODIFY COLUMN user_id INT NOT NULL,
            DROP COLUMN old_user_id;
        DROP TABLE care.supervisions;
        RENAME TABLE care.supervisions_new TO care.supervisions;
    END IF;
END;
