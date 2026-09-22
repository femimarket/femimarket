BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'shifts' AND COLUMN_NAME = 'user_id' AND DATA_TYPE <> 'uuid') THEN
        ALTER TABLE care.shifts MODIFY COLUMN user_id UUID NOT NULL;
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'shifts' AND COLUMN_NAME = 'user_id') THEN
        ALTER TABLE care.shifts ADD CONSTRAINT `fk-shifts-user_id` FOREIGN KEY IF NOT EXISTS `fk-shifts-user_id` (user_id) REFERENCES care.users (id);
    END IF;
END;
