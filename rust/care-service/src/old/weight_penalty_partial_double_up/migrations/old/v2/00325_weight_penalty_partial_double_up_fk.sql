ALTER TABLE care.weight_penalty_partial_double_up
    ADD CONSTRAINT `fk-weight_penalty_partial_double_up-user_id` FOREIGN KEY IF NOT EXISTS (user_id) REFERENCES user.users (id);
