BEGIN NOT ATOMIC
    ALTER TABLE care.prospects DROP FOREIGN KEY IF EXISTS `fk-prospects-user_id`;
    ALTER TABLE care.prospects ADD CONSTRAINT `fk-prospects-user_id` FOREIGN KEY IF NOT EXISTS `fk-prospects-user_id` (user_id) REFERENCES user.users (id);
END;
