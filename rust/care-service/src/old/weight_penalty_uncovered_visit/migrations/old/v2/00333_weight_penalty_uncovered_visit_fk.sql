ALTER TABLE care.weight_penalty_uncovered_visit
    ADD CONSTRAINT `fk-weight_penalty_uncovered_visit-user_id` FOREIGN KEY IF NOT EXISTS (user_id) REFERENCES user.users (id);
