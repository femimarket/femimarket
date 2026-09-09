ALTER TABLE IF EXISTS care.time_rules MODIFY COLUMN user_id UUID NOT NULL;
ALTER TABLE IF EXISTS care.time_rules ADD CONSTRAINT `fk-time_rules-user_id` FOREIGN KEY IF NOT EXISTS `fk-time_rules-user_id` (user_id) REFERENCES care.users (id);
