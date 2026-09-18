BEGIN NOT ATOMIC
    ALTER TABLE care.banned_double_ups DROP FOREIGN KEY IF EXISTS `fk-banned_double_ups-user_id`;
    ALTER TABLE care.banned_double_ups ADD CONSTRAINT `fk-banned_double_ups-user_id` FOREIGN KEY IF NOT EXISTS `fk-banned_double_ups-user_id` (user_id) REFERENCES user.users (id);
END;
