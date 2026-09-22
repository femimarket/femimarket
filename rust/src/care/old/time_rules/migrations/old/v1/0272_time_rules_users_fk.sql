BEGIN NOT ATOMIC
    ALTER TABLE care.time_rules DROP FOREIGN KEY IF EXISTS `fk-time_rules-user_id`;
    ALTER TABLE care.time_rules ADD CONSTRAINT `fk-time_rules-user_id` FOREIGN KEY IF NOT EXISTS `fk-time_rules-user_id` (user_id) REFERENCES user.users (id);
END;
