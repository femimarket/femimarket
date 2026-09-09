ALTER TABLE IF EXISTS care.assignments MODIFY COLUMN shift_id VARCHAR(36) NOT NULL;
ALTER TABLE IF EXISTS care.assignments MODIFY COLUMN shift_id UUID NOT NULL;
ALTER TABLE IF EXISTS care.assignments ADD CONSTRAINT `fk-assignments-shift_id` FOREIGN KEY IF NOT EXISTS `fk-assignments-shift_id` (shift_id) REFERENCES care.shifts (id);
