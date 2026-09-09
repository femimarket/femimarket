ALTER TABLE IF EXISTS care.weight_solver_max_seconds MODIFY COLUMN user_id UUID NOT NULL;
ALTER TABLE IF EXISTS care.weight_solver_max_seconds ADD CONSTRAINT `fk-weight_solver_max_seconds-user_id` FOREIGN KEY IF NOT EXISTS `fk-weight_solver_max_seconds-user_id` (user_id) REFERENCES care.users (id);
