ALTER TABLE care.carer_rules
    ADD CONSTRAINT `fk-carer_rules-shift_id` FOREIGN KEY IF NOT EXISTS (shift_id) REFERENCES care.shifts (id),
    ADD CONSTRAINT `fk-carer_rules-user_id` FOREIGN KEY IF NOT EXISTS (user_id) REFERENCES user.users (id);
