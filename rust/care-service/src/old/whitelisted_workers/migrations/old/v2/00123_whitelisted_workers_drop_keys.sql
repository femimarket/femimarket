BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'whitelists' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.whitelisted_workers DROP FOREIGN KEY IF EXISTS `1`, DROP FOREIGN KEY IF EXISTS `fk-whitelisted_workers-whitelist_id`;
    END IF;
END;
