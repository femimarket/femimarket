BEGIN NOT ATOMIC
    IF (SELECT DATA_TYPE FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'shifts' AND COLUMN_NAME = 'id') <> 'uuid' THEN
        ALTER TABLE IF EXISTS care.early_leave_rules DROP FOREIGN KEY IF EXISTS `fk-early_leave_rules-shift_id`;
        ALTER TABLE IF EXISTS care.early_leave_rules DROP FOREIGN KEY IF EXISTS `early_leave_rules_ibfk_1`;
        ALTER TABLE IF EXISTS care.early_leave_rules DROP FOREIGN KEY IF EXISTS `1`;
    END IF;
END;
