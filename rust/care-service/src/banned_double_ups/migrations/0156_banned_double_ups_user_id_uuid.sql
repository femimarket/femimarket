ALTER TABLE IF EXISTS care.banned_double_ups MODIFY COLUMN user_id UUID NOT NULL;
ALTER TABLE IF EXISTS care.banned_double_ups ADD CONSTRAINT `fk-banned_double_ups-user_id` FOREIGN KEY IF NOT EXISTS `fk-banned_double_ups-user_id` (user_id) REFERENCES care.users (id);
