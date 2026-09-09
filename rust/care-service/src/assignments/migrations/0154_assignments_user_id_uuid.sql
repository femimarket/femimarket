ALTER TABLE IF EXISTS care.assignments MODIFY COLUMN user_id UUID NOT NULL;
ALTER TABLE IF EXISTS care.assignments ADD CONSTRAINT `fk-assignments-user_id` FOREIGN KEY IF NOT EXISTS `fk-assignments-user_id` (user_id) REFERENCES care.users (id);
