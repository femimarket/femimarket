BEGIN NOT ATOMIC
    ALTER TABLE care.blacklists DROP FOREIGN KEY IF EXISTS `fk-blacklists-user_id`;
    ALTER TABLE care.blacklists ADD CONSTRAINT `fk-blacklists-user_id` FOREIGN KEY IF NOT EXISTS `fk-blacklists-user_id` (user_id) REFERENCES user.users (id);
END;
