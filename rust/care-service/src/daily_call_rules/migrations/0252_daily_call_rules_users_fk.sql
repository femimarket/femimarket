BEGIN NOT ATOMIC
    ALTER TABLE care.daily_call_rules DROP FOREIGN KEY IF EXISTS `fk-daily_call_rules-user_id`;
    ALTER TABLE care.daily_call_rules ADD CONSTRAINT `fk-daily_call_rules-user_id` FOREIGN KEY IF NOT EXISTS `fk-daily_call_rules-user_id` (user_id) REFERENCES user.users (id);
END;
