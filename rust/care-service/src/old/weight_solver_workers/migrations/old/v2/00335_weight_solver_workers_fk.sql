ALTER TABLE care.weight_solver_workers
    ADD CONSTRAINT `fk-weight_solver_workers-user_id` FOREIGN KEY IF NOT EXISTS (user_id) REFERENCES user.users (id);
