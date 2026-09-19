BEGIN NOT ATOMIC
    ALTER TABLE care.weight_penalty_per_minute_start_moved DROP FOREIGN KEY IF EXISTS `fk-weight_penalty_per_minute_start_moved-user_id`;
    ALTER TABLE care.weight_penalty_per_minute_start_moved ADD CONSTRAINT `fk-weight_penalty_per_minute_start_moved-user_id` FOREIGN KEY IF NOT EXISTS `fk-weight_penalty_per_minute_start_moved-user_id` (user_id) REFERENCES user.users (id);
END;
