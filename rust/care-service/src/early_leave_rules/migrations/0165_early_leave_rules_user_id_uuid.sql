ALTER TABLE IF EXISTS care.early_leave_rules MODIFY COLUMN user_id UUID NOT NULL;
ALTER TABLE IF EXISTS care.early_leave_rules ADD CONSTRAINT `fk-early_leave_rules-user_id` FOREIGN KEY IF NOT EXISTS `fk-early_leave_rules-user_id` (user_id) REFERENCES care.users (id);
