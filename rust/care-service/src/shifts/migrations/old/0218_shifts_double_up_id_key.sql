BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'shifts' AND COLUMN_NAME = 'double_up_id') THEN
        ALTER TABLE care.shifts ADD CONSTRAINT `fk-shifts-double_up_id` FOREIGN KEY IF NOT EXISTS `fk-shifts-double_up_id` (double_up_id) REFERENCES care.shifts (id);
    END IF;
END;
