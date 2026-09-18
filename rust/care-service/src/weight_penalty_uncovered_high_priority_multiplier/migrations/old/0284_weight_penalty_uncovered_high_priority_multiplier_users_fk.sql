BEGIN NOT ATOMIC
    ALTER TABLE care.weight_penalty_uncovered_high_priority_multiplier DROP FOREIGN KEY IF EXISTS `fk-weight_penalty_uncovered_high_priority_multiplier-user_id`;
    ALTER TABLE care.weight_penalty_uncovered_high_priority_multiplier ADD CONSTRAINT `fk-weight_penalty_uncovered_high_priority_multiplier-user_id` FOREIGN KEY IF NOT EXISTS `fk-weight_penalty_uncovered_high_priority_multiplier-user_id` (user_id) REFERENCES user.users (id);
END;
