BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'preferences' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.preferred_workers DROP FOREIGN KEY IF EXISTS `1`, DROP FOREIGN KEY IF EXISTS `fk-preferred_workers-preference_id`;
    END IF;
END;
