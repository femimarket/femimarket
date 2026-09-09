ALTER TABLE IF EXISTS care.weight_solver_workers MODIFY COLUMN user_id UUID NOT NULL;
ALTER TABLE IF EXISTS care.weight_solver_workers ADD CONSTRAINT `fk-weight_solver_workers-user_id` FOREIGN KEY IF NOT EXISTS `fk-weight_solver_workers-user_id` (user_id) REFERENCES care.users (id);
