BEGIN NOT ATOMIC
    ALTER TABLE care.passenger_rules DROP FOREIGN KEY IF EXISTS `fk-passenger_rules-user_id`;
    ALTER TABLE care.passenger_rules ADD CONSTRAINT `fk-passenger_rules-user_id` FOREIGN KEY IF NOT EXISTS `fk-passenger_rules-user_id` (user_id) REFERENCES user.users (id);
END;
