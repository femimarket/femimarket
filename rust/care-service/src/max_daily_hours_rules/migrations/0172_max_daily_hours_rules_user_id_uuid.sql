BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'max_daily_hours_rules' AND COLUMN_NAME = 'user_id' AND NOT (DATA_TYPE = 'uuid' AND IS_NULLABLE = 'NO')) THEN
        ALTER TABLE IF EXISTS care.max_daily_hours_rules MODIFY COLUMN user_id UUID NOT NULL;
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'max_daily_hours_rules' AND COLUMN_NAME = 'user_id') THEN
        ALTER TABLE IF EXISTS care.max_daily_hours_rules ADD CONSTRAINT `fk-max_daily_hours_rules-user_id` FOREIGN KEY IF NOT EXISTS `fk-max_daily_hours_rules-user_id` (user_id) REFERENCES care.users (id);
    END IF;
END;
