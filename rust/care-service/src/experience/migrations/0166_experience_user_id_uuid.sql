BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'experience' AND COLUMN_NAME = 'user_id' AND NOT (DATA_TYPE = 'uuid' AND IS_NULLABLE = 'YES')) THEN
        ALTER TABLE IF EXISTS care.experience MODIFY COLUMN user_id UUID NULL;
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'experience' AND COLUMN_NAME = 'user_id') THEN
        ALTER TABLE IF EXISTS care.experience ADD CONSTRAINT `fk-experience-user_id` FOREIGN KEY IF NOT EXISTS `fk-experience-user_id` (user_id) REFERENCES care.users (id);
    END IF;
END;
