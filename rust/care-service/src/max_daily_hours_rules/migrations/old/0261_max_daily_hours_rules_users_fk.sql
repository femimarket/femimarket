BEGIN NOT ATOMIC
    ALTER TABLE care.max_daily_hours_rules DROP FOREIGN KEY IF EXISTS `fk-max_daily_hours_rules-user_id`;
    ALTER TABLE care.max_daily_hours_rules ADD CONSTRAINT `fk-max_daily_hours_rules-user_id` FOREIGN KEY IF NOT EXISTS `fk-max_daily_hours_rules-user_id` (user_id) REFERENCES user.users (id);
END;
