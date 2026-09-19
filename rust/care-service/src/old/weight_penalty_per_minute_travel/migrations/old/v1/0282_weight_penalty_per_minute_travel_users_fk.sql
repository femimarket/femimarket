BEGIN NOT ATOMIC
    ALTER TABLE care.weight_penalty_per_minute_travel DROP FOREIGN KEY IF EXISTS `fk-weight_penalty_per_minute_travel-user_id`;
    ALTER TABLE care.weight_penalty_per_minute_travel ADD CONSTRAINT `fk-weight_penalty_per_minute_travel-user_id` FOREIGN KEY IF NOT EXISTS `fk-weight_penalty_per_minute_travel-user_id` (user_id) REFERENCES user.users (id);
END;
