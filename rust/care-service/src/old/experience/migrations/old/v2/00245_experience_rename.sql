BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'experience' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.experience_new
            DROP COLUMN old_user_id;
        DROP TABLE care.experience;
        RENAME TABLE care.experience_new TO care.experience;
    END IF;
END;
