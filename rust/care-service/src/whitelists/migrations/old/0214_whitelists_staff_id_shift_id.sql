BEGIN NOT ATOMIC
    ALTER TABLE care.whitelists ADD COLUMN IF NOT EXISTS staff_id UUID NOT NULL;
    ALTER TABLE care.whitelists ADD COLUMN IF NOT EXISTS shift_id UUID NOT NULL;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'whitelists' AND COLUMN_NAME = 'staff_id') THEN
        ALTER TABLE care.whitelists ADD CONSTRAINT `fk-whitelists-staff_id` FOREIGN KEY IF NOT EXISTS `fk-whitelists-staff_id` (staff_id) REFERENCES care.users (id);
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'whitelists' AND COLUMN_NAME = 'shift_id') THEN
        ALTER TABLE care.whitelists ADD CONSTRAINT `fk-whitelists-shift_id` FOREIGN KEY IF NOT EXISTS `fk-whitelists-shift_id` (shift_id) REFERENCES care.shifts (id);
    END IF;
END;
