ALTER TABLE care.weight_penalty_uncovered_high_priority_multiplier
    ADD CONSTRAINT `fk-weight_penalty_uncovered_high_priority_multiplier-user_id` FOREIGN KEY IF NOT EXISTS (user_id) REFERENCES user.users (id);
