ALTER TABLE IF EXISTS care.weight_penalty_uncovered_visit MODIFY COLUMN user_id UUID NOT NULL;
ALTER TABLE IF EXISTS care.weight_penalty_uncovered_visit ADD CONSTRAINT `fk-weight_penalty_uncovered_visit-user_id` FOREIGN KEY IF NOT EXISTS `fk-weight_penalty_uncovered_visit-user_id` (user_id) REFERENCES care.users (id);
