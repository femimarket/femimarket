BEGIN NOT ATOMIC
    IF (SELECT DATA_TYPE FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'back_to_back_rules' AND COLUMN_NAME = 'shift1_id') <> 'uuid' THEN
        ALTER TABLE IF EXISTS care.back_to_back_rules MODIFY COLUMN shift1_id VARCHAR(36) NOT NULL;
        ALTER TABLE IF EXISTS care.back_to_back_rules MODIFY COLUMN shift1_id UUID NOT NULL;
    END IF;
    IF (SELECT DATA_TYPE FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'back_to_back_rules' AND COLUMN_NAME = 'shift2_id') <> 'uuid' THEN
        ALTER TABLE IF EXISTS care.back_to_back_rules MODIFY COLUMN shift2_id VARCHAR(36) NOT NULL;
        ALTER TABLE IF EXISTS care.back_to_back_rules MODIFY COLUMN shift2_id UUID NOT NULL;
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'back_to_back_rules' AND COLUMN_NAME = 'shift1_id') THEN
        ALTER TABLE IF EXISTS care.back_to_back_rules ADD CONSTRAINT `fk-back_to_back_rules-shift1_id` FOREIGN KEY IF NOT EXISTS `fk-back_to_back_rules-shift1_id` (shift1_id) REFERENCES care.shifts (id);
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'back_to_back_rules' AND COLUMN_NAME = 'shift2_id') THEN
        ALTER TABLE IF EXISTS care.back_to_back_rules ADD CONSTRAINT `fk-back_to_back_rules-shift2_id` FOREIGN KEY IF NOT EXISTS `fk-back_to_back_rules-shift2_id` (shift2_id) REFERENCES care.shifts (id);
    END IF;
END;
