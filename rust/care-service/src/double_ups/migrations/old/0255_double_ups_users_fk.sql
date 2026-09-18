BEGIN NOT ATOMIC
    ALTER TABLE care.double_ups DROP FOREIGN KEY IF EXISTS `fk-double_ups-user_id`;
    ALTER TABLE care.double_ups ADD CONSTRAINT `fk-double_ups-user_id` FOREIGN KEY IF NOT EXISTS `fk-double_ups-user_id` (user_id) REFERENCES user.users (id);
END;
