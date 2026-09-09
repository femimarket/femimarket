ALTER TABLE IF EXISTS care.weight_penalty_non_preferred_worker MODIFY COLUMN user_id UUID NOT NULL;
ALTER TABLE IF EXISTS care.weight_penalty_non_preferred_worker ADD CONSTRAINT `fk-weight_penalty_non_preferred_worker-user_id` FOREIGN KEY IF NOT EXISTS `fk-weight_penalty_non_preferred_worker-user_id` (user_id) REFERENCES care.users (id);
