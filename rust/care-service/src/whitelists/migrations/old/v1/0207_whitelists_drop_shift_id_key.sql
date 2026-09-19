BEGIN NOT ATOMIC
    IF (SELECT DATA_TYPE FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'shifts' AND COLUMN_NAME = 'id') <> 'uuid' THEN
        ALTER TABLE IF EXISTS care.whitelists DROP FOREIGN KEY IF EXISTS `fk-whitelists-shift_id`;
    END IF;
END;
