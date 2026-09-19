BEGIN NOT ATOMIC
    ALTER TABLE care.preferences DROP FOREIGN KEY IF EXISTS `fk-preferences-user_id`;
    ALTER TABLE care.preferences ADD CONSTRAINT `fk-preferences-user_id` FOREIGN KEY IF NOT EXISTS `fk-preferences-user_id` (user_id) REFERENCES user.users (id);
END;
