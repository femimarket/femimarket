ALTER TABLE care.weight_penalty_per_minute_early_leave
    ADD CONSTRAINT `fk-weight_penalty_per_minute_early_leave-user_id` FOREIGN KEY IF NOT EXISTS (user_id) REFERENCES user.users (id);
