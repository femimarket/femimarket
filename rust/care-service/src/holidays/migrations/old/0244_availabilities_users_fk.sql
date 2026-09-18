BEGIN NOT ATOMIC
    ALTER TABLE care.availabilities DROP FOREIGN KEY IF EXISTS `fk-availabilities-user_id`;
    ALTER TABLE care.availabilities ADD CONSTRAINT `fk-availabilities-user_id` FOREIGN KEY IF NOT EXISTS `fk-availabilities-user_id` (user_id) REFERENCES user.users (id);
END;
