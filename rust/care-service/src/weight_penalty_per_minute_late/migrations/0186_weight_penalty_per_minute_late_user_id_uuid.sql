ALTER TABLE IF EXISTS care.weight_penalty_per_minute_late MODIFY COLUMN user_id UUID NOT NULL;
ALTER TABLE IF EXISTS care.weight_penalty_per_minute_late ADD CONSTRAINT `fk-weight_penalty_per_minute_late-user_id` FOREIGN KEY IF NOT EXISTS `fk-weight_penalty_per_minute_late-user_id` (user_id) REFERENCES care.users (id);
