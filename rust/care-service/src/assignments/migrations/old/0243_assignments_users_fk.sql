BEGIN NOT ATOMIC
    ALTER TABLE care.assignments DROP FOREIGN KEY IF EXISTS `fk-assignments-user_id`;
    ALTER TABLE care.assignments ADD CONSTRAINT `fk-assignments-user_id` FOREIGN KEY IF NOT EXISTS `fk-assignments-user_id` (user_id) REFERENCES user.users (id);
END;
