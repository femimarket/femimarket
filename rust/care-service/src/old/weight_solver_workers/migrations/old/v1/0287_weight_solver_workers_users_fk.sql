BEGIN NOT ATOMIC
    ALTER TABLE care.weight_solver_workers DROP FOREIGN KEY IF EXISTS `fk-weight_solver_workers-user_id`;
    ALTER TABLE care.weight_solver_workers ADD CONSTRAINT `fk-weight_solver_workers-user_id` FOREIGN KEY IF NOT EXISTS `fk-weight_solver_workers-user_id` (user_id) REFERENCES user.users (id);
END;
