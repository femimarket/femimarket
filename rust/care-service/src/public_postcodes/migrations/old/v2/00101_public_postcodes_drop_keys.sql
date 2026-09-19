BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'user' AND TABLE_NAME = 'users' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.public_postcodes DROP FOREIGN KEY IF EXISTS `fk-public_postcodes-user_id`;
    END IF;
END;
