ALTER TABLE IF EXISTS care.weekly_hours MODIFY COLUMN user_id UUID NULL;
ALTER TABLE IF EXISTS care.weekly_hours ADD CONSTRAINT `fk-weekly_hours-user_id` FOREIGN KEY IF NOT EXISTS `fk-weekly_hours-user_id` (user_id) REFERENCES care.users (id);
