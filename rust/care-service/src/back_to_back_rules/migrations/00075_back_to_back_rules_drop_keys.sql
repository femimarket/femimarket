BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'shifts' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.back_to_back_rules DROP FOREIGN KEY IF EXISTS `fk-back_to_back_rules-shift1_id`, DROP FOREIGN KEY IF EXISTS `fk-back_to_back_rules-shift2_id`;
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'user' AND TABLE_NAME = 'users' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.back_to_back_rules DROP FOREIGN KEY IF EXISTS `fk-back_to_back_rules-user_id`;
    END IF;
END;
