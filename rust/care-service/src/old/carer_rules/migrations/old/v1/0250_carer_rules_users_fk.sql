BEGIN NOT ATOMIC
    ALTER TABLE care.carer_rules DROP FOREIGN KEY IF EXISTS `fk-carer_rules-user_id`;
    ALTER TABLE care.carer_rules ADD CONSTRAINT `fk-carer_rules-user_id` FOREIGN KEY IF NOT EXISTS `fk-carer_rules-user_id` (user_id) REFERENCES user.users (id);
END;
