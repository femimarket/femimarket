ALTER TABLE care.double_ups
    ADD CONSTRAINT `1` FOREIGN KEY IF NOT EXISTS (staff_id) REFERENCES care.staffs (id),
    ADD CONSTRAINT `fk-double_ups-user_id` FOREIGN KEY IF NOT EXISTS (user_id) REFERENCES user.users (id);
