ALTER TABLE care.weight_penalty_non_preferred_worker
    ADD CONSTRAINT `fk-weight_penalty_non_preferred_worker-user_id` FOREIGN KEY IF NOT EXISTS (user_id) REFERENCES user.users (id);
