ALTER TABLE IF EXISTS care.back_to_back_rules MODIFY COLUMN shift1_id VARCHAR(36) NOT NULL;
ALTER TABLE IF EXISTS care.back_to_back_rules MODIFY COLUMN shift1_id UUID NOT NULL;
ALTER TABLE IF EXISTS care.back_to_back_rules MODIFY COLUMN shift2_id VARCHAR(36) NOT NULL;
ALTER TABLE IF EXISTS care.back_to_back_rules MODIFY COLUMN shift2_id UUID NOT NULL;
ALTER TABLE IF EXISTS care.back_to_back_rules ADD CONSTRAINT `fk-back_to_back_rules-shift1_id` FOREIGN KEY IF NOT EXISTS `fk-back_to_back_rules-shift1_id` (shift1_id) REFERENCES care.shifts (id);
ALTER TABLE IF EXISTS care.back_to_back_rules ADD CONSTRAINT `fk-back_to_back_rules-shift2_id` FOREIGN KEY IF NOT EXISTS `fk-back_to_back_rules-shift2_id` (shift2_id) REFERENCES care.shifts (id);
