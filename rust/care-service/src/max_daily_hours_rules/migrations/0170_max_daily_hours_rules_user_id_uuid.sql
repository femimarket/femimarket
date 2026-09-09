ALTER TABLE IF EXISTS care.max_daily_hours_rules MODIFY COLUMN user_id UUID NOT NULL;
ALTER TABLE IF EXISTS care.max_daily_hours_rules ADD CONSTRAINT `fk-max_daily_hours_rules-user_id` FOREIGN KEY IF NOT EXISTS `fk-max_daily_hours_rules-user_id` (user_id) REFERENCES care.users (id);
