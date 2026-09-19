BEGIN NOT ATOMIC
    ALTER TABLE care.break_rules DROP FOREIGN KEY IF EXISTS `fk-break_rules-user_id`;
    ALTER TABLE care.break_rules ADD CONSTRAINT `fk-break_rules-user_id` FOREIGN KEY IF NOT EXISTS `fk-break_rules-user_id` (user_id) REFERENCES user.users (id);
END;
