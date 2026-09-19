ALTER TABLE care.back_to_back_rules
    ADD CONSTRAINT `fk-back_to_back_rules-shift1_id` FOREIGN KEY IF NOT EXISTS (shift1_id) REFERENCES care.shifts (id),
    ADD CONSTRAINT `fk-back_to_back_rules-shift2_id` FOREIGN KEY IF NOT EXISTS (shift2_id) REFERENCES care.shifts (id),
    ADD CONSTRAINT `fk-back_to_back_rules-user_id` FOREIGN KEY IF NOT EXISTS (user_id) REFERENCES user.users (id);
