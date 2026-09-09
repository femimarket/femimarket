ALTER TABLE IF EXISTS care.carer_rules MODIFY COLUMN shift_id VARCHAR(36) NOT NULL;
ALTER TABLE IF EXISTS care.carer_rules MODIFY COLUMN shift_id UUID NOT NULL;
ALTER TABLE IF EXISTS care.carer_rules ADD CONSTRAINT `fk-carer_rules-shift_id` FOREIGN KEY IF NOT EXISTS `fk-carer_rules-shift_id` (shift_id) REFERENCES care.shifts (id);
