ALTER TABLE care.banned_double_ups
    ADD CONSTRAINT `1` FOREIGN KEY IF NOT EXISTS (staff_id) REFERENCES care.staffs (id),
    ADD CONSTRAINT `2` FOREIGN KEY IF NOT EXISTS (partner_id) REFERENCES care.staffs (id),
    ADD CONSTRAINT `fk-banned_double_ups-user_id` FOREIGN KEY IF NOT EXISTS (user_id) REFERENCES user.users (id);
