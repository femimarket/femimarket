BEGIN NOT ATOMIC
    ALTER TABLE care.weight_penalty_uncovered_visit DROP FOREIGN KEY IF EXISTS `fk-weight_penalty_uncovered_visit-user_id`;
    ALTER TABLE care.weight_penalty_uncovered_visit ADD CONSTRAINT `fk-weight_penalty_uncovered_visit-user_id` FOREIGN KEY IF NOT EXISTS `fk-weight_penalty_uncovered_visit-user_id` (user_id) REFERENCES user.users (id);
END;
