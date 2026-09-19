BEGIN NOT ATOMIC
    ALTER TABLE care.public_postcodes DROP FOREIGN KEY IF EXISTS `fk-public_postcodes-user_id`;
    ALTER TABLE care.public_postcodes ADD CONSTRAINT `fk-public_postcodes-user_id` FOREIGN KEY IF NOT EXISTS `fk-public_postcodes-user_id` (user_id) REFERENCES user.users (id);
END;
