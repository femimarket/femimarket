BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'user' AND TABLE_NAME = 'users' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.banned_double_ups DROP FOREIGN KEY IF EXISTS `fk-banned_double_ups-user_id`;
    END IF;
END;
