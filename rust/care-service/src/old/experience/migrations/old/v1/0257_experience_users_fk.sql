BEGIN NOT ATOMIC
    ALTER TABLE care.experience DROP FOREIGN KEY IF EXISTS `fk-experience-user_id`;
    ALTER TABLE care.experience ADD CONSTRAINT `fk-experience-user_id` FOREIGN KEY IF NOT EXISTS `fk-experience-user_id` (user_id) REFERENCES user.users (id);
END;
