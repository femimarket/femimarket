BEGIN NOT ATOMIC
    ALTER TABLE care.gender_rules DROP FOREIGN KEY IF EXISTS `fk-gender_rules-user_id`;
    ALTER TABLE care.gender_rules ADD CONSTRAINT `fk-gender_rules-user_id` FOREIGN KEY IF NOT EXISTS `fk-gender_rules-user_id` (user_id) REFERENCES user.users (id);
END;
