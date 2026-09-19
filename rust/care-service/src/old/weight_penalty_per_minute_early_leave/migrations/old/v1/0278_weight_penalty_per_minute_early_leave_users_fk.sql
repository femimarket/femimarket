BEGIN NOT ATOMIC
    ALTER TABLE care.weight_penalty_per_minute_early_leave DROP FOREIGN KEY IF EXISTS `fk-weight_penalty_per_minute_early_leave-user_id`;
    ALTER TABLE care.weight_penalty_per_minute_early_leave ADD CONSTRAINT `fk-weight_penalty_per_minute_early_leave-user_id` FOREIGN KEY IF NOT EXISTS `fk-weight_penalty_per_minute_early_leave-user_id` (user_id) REFERENCES user.users (id);
END;
