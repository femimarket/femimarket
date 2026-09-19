BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'user' AND TABLE_NAME = 'users' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.availabilities DROP FOREIGN KEY IF EXISTS `fk-availabilities-user_id`;
    END IF;
END;
