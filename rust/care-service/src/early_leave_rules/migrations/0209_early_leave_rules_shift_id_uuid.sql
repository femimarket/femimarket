ALTER TABLE IF EXISTS care.early_leave_rules MODIFY COLUMN shift_id VARCHAR(36) NOT NULL;
ALTER TABLE IF EXISTS care.early_leave_rules MODIFY COLUMN shift_id UUID NOT NULL;
ALTER TABLE IF EXISTS care.early_leave_rules ADD CONSTRAINT `fk-early_leave_rules-shift_id` FOREIGN KEY IF NOT EXISTS `fk-early_leave_rules-shift_id` (shift_id) REFERENCES care.shifts (id);
