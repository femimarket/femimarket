ALTER TABLE IF EXISTS care.daily_call_rules MODIFY COLUMN user_id UUID NOT NULL;
ALTER TABLE IF EXISTS care.daily_call_rules ADD CONSTRAINT `fk-daily_call_rules-user_id` FOREIGN KEY IF NOT EXISTS `fk-daily_call_rules-user_id` (user_id) REFERENCES care.users (id);
