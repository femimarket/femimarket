BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'blacklists' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.blacklisted_workers DROP FOREIGN KEY IF EXISTS `1`, DROP FOREIGN KEY IF EXISTS `fk-blacklisted_workers-blacklist_id`;
    END IF;
END;
