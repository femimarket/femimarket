ALTER TABLE care.break_rules
    ADD CONSTRAINT `1` FOREIGN KEY IF NOT EXISTS (staff_id) REFERENCES care.staffs (id),
    ADD CONSTRAINT `fk-break_rules-user_id` FOREIGN KEY IF NOT EXISTS (user_id) REFERENCES user.users (id);
