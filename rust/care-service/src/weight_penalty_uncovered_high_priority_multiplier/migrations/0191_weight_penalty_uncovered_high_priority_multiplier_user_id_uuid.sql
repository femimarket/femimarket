ALTER TABLE IF EXISTS care.weight_penalty_uncovered_high_priority_multiplier MODIFY COLUMN user_id UUID NOT NULL;
ALTER TABLE IF EXISTS care.weight_penalty_uncovered_high_priority_multiplier ADD CONSTRAINT `fk-weight_penalty_uncovered_high_priority_multiplier-user_id` FOREIGN KEY IF NOT EXISTS `fk-weight_penalty_uncovered_high_priority_multiplier-user_id` (user_id) REFERENCES care.users (id);
