BEGIN NOT ATOMIC
    ALTER TABLE care.early_leave_rules DROP FOREIGN KEY IF EXISTS `fk-early_leave_rules-user_id`;
    ALTER TABLE care.early_leave_rules ADD CONSTRAINT `fk-early_leave_rules-user_id` FOREIGN KEY IF NOT EXISTS `fk-early_leave_rules-user_id` (user_id) REFERENCES user.users (id);
END;
