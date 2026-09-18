ALTER TABLE care.assignments
    ADD CONSTRAINT `1` FOREIGN KEY IF NOT EXISTS (rota_id) REFERENCES care.rota (id),
    ADD CONSTRAINT `3` FOREIGN KEY IF NOT EXISTS (staff_id) REFERENCES care.staffs (id),
    ADD CONSTRAINT `4` FOREIGN KEY IF NOT EXISTS (assignment_type_id) REFERENCES care.assignment_types (id),
    ADD CONSTRAINT `fk-assignments-shift_id` FOREIGN KEY IF NOT EXISTS (shift_id) REFERENCES care.shifts (id),
    ADD CONSTRAINT `fk-assignments-user_id` FOREIGN KEY IF NOT EXISTS (user_id) REFERENCES user.users (id);
