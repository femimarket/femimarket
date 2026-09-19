BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'user' AND TABLE_NAME = 'users' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.whitelists DROP FOREIGN KEY IF EXISTS `fk-whitelists-created_by`, DROP FOREIGN KEY IF EXISTS `fk-whitelists-staff_id`, DROP FOREIGN KEY IF EXISTS `fk-whitelists-updated_by`;
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'shifts' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.whitelists DROP FOREIGN KEY IF EXISTS `fk-whitelists-shift_id`;
    END IF;
END;
