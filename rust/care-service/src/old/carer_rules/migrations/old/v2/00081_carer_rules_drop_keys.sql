BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'shifts' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.carer_rules DROP FOREIGN KEY IF EXISTS `fk-carer_rules-shift_id`;
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'user' AND TABLE_NAME = 'users' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.carer_rules DROP FOREIGN KEY IF EXISTS `fk-carer_rules-user_id`;
    END IF;
END;
