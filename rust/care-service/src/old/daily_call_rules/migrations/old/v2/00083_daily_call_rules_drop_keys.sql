BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'user' AND TABLE_NAME = 'users' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.daily_call_rules DROP FOREIGN KEY IF EXISTS `fk-daily_call_rules-user_id`;
    END IF;
END;
