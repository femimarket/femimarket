BEGIN NOT ATOMIC
    ALTER TABLE care.lateness_rules DROP FOREIGN KEY IF EXISTS `fk-lateness_rules-user_id`;
    ALTER TABLE care.lateness_rules ADD CONSTRAINT `fk-lateness_rules-user_id` FOREIGN KEY IF NOT EXISTS `fk-lateness_rules-user_id` (user_id) REFERENCES user.users (id);
END;
