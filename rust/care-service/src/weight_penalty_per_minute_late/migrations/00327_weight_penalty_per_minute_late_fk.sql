ALTER TABLE care.weight_penalty_per_minute_late
    ADD CONSTRAINT `fk-weight_penalty_per_minute_late-user_id` FOREIGN KEY IF NOT EXISTS (user_id) REFERENCES user.users (id);
