BEGIN NOT ATOMIC
    ALTER TABLE care.weight_solver_max_seconds DROP FOREIGN KEY IF EXISTS `fk-weight_solver_max_seconds-user_id`;
    ALTER TABLE care.weight_solver_max_seconds ADD CONSTRAINT `fk-weight_solver_max_seconds-user_id` FOREIGN KEY IF NOT EXISTS `fk-weight_solver_max_seconds-user_id` (user_id) REFERENCES user.users (id);
END;
