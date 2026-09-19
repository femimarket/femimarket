BEGIN NOT ATOMIC
    ALTER TABLE care.packages DROP FOREIGN KEY IF EXISTS `fk-packages-user_id`;
    ALTER TABLE care.packages ADD CONSTRAINT `fk-packages-user_id` FOREIGN KEY IF NOT EXISTS `fk-packages-user_id` (user_id) REFERENCES user.users (id);
END;
