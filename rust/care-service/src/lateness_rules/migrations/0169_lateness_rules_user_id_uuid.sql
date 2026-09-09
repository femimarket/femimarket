ALTER TABLE IF EXISTS care.lateness_rules MODIFY COLUMN user_id UUID NOT NULL;
ALTER TABLE IF EXISTS care.lateness_rules ADD CONSTRAINT `fk-lateness_rules-user_id` FOREIGN KEY IF NOT EXISTS `fk-lateness_rules-user_id` (user_id) REFERENCES care.users (id);
