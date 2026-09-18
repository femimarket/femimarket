ALTER TABLE care.early_leave_rules
    ADD CONSTRAINT `fk-early_leave_rules-shift_id` FOREIGN KEY IF NOT EXISTS (shift_id) REFERENCES care.shifts (id),
    ADD CONSTRAINT `fk-early_leave_rules-user_id` FOREIGN KEY IF NOT EXISTS (user_id) REFERENCES user.users (id);
