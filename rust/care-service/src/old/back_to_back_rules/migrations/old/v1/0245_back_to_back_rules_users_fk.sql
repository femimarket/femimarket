BEGIN NOT ATOMIC
    ALTER TABLE care.back_to_back_rules DROP FOREIGN KEY IF EXISTS `fk-back_to_back_rules-user_id`;
    ALTER TABLE care.back_to_back_rules ADD CONSTRAINT `fk-back_to_back_rules-user_id` FOREIGN KEY IF NOT EXISTS `fk-back_to_back_rules-user_id` (user_id) REFERENCES user.users (id);
END;
