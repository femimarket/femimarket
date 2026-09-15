BEGIN NOT ATOMIC
    IF (SELECT DATA_TYPE FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'shifts' AND COLUMN_NAME = 'id') <> 'uuid' THEN
        ALTER TABLE IF EXISTS care.assignments DROP FOREIGN KEY IF EXISTS `fk-assignments-shift_id`;
        ALTER TABLE IF EXISTS care.assignments DROP FOREIGN KEY IF EXISTS `assignments_ibfk_2`;
        ALTER TABLE IF EXISTS care.assignments DROP FOREIGN KEY IF EXISTS `2`;
    END IF;
END;
