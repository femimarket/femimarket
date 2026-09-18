ALTER TABLE care.weight_solver_max_seconds
    ADD CONSTRAINT `fk-weight_solver_max_seconds-user_id` FOREIGN KEY IF NOT EXISTS (user_id) REFERENCES user.users (id);
