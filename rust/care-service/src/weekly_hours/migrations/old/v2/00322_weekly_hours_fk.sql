ALTER TABLE care.weekly_hours
    ADD CONSTRAINT `fk-weekly_hours-user_id` FOREIGN KEY IF NOT EXISTS (user_id) REFERENCES user.users (id);
