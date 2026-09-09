ALTER TABLE IF EXISTS care.weight_penalty_per_minute_start_moved MODIFY COLUMN user_id UUID NOT NULL;
ALTER TABLE IF EXISTS care.weight_penalty_per_minute_start_moved ADD CONSTRAINT `fk-weight_penalty_per_minute_start_moved-user_id` FOREIGN KEY IF NOT EXISTS `fk-weight_penalty_per_minute_start_moved-user_id` (user_id) REFERENCES care.users (id);
