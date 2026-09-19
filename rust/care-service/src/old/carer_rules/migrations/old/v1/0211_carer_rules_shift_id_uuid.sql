BEGIN NOT ATOMIC
    IF (SELECT DATA_TYPE FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'carer_rules' AND COLUMN_NAME = 'shift_id') <> 'uuid' THEN
        ALTER TABLE IF EXISTS care.carer_rules MODIFY COLUMN shift_id VARCHAR(36) NOT NULL;
        ALTER TABLE IF EXISTS care.carer_rules MODIFY COLUMN shift_id UUID NOT NULL;
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'carer_rules' AND COLUMN_NAME = 'shift_id') THEN
        ALTER TABLE IF EXISTS care.carer_rules ADD CONSTRAINT `fk-carer_rules-shift_id` FOREIGN KEY IF NOT EXISTS `fk-carer_rules-shift_id` (shift_id) REFERENCES care.shifts (id);
    END IF;
END;
