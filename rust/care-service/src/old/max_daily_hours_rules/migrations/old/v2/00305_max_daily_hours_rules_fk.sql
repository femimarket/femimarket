ALTER TABLE care.max_daily_hours_rules
    ADD CONSTRAINT `1` FOREIGN KEY IF NOT EXISTS (staff_id) REFERENCES care.staffs (id),
    ADD CONSTRAINT `fk-max_daily_hours_rules-user_id` FOREIGN KEY IF NOT EXISTS (user_id) REFERENCES user.users (id);
