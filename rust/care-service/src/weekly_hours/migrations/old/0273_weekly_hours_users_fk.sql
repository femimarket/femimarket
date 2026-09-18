BEGIN NOT ATOMIC
    ALTER TABLE care.weekly_hours DROP FOREIGN KEY IF EXISTS `fk-weekly_hours-user_id`;
    ALTER TABLE care.weekly_hours ADD CONSTRAINT `fk-weekly_hours-user_id` FOREIGN KEY IF NOT EXISTS `fk-weekly_hours-user_id` (user_id) REFERENCES user.users (id);
END;
