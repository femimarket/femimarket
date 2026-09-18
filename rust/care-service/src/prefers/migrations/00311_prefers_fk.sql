ALTER TABLE care.prefers
    ADD CONSTRAINT `fk-prefers-created_by` FOREIGN KEY IF NOT EXISTS (created_by) REFERENCES user.users (id),
    ADD CONSTRAINT `fk-prefers-shift_id` FOREIGN KEY IF NOT EXISTS (shift_id) REFERENCES care.shifts (id),
    ADD CONSTRAINT `fk-prefers-staff_id` FOREIGN KEY IF NOT EXISTS (staff_id) REFERENCES user.users (id),
    ADD CONSTRAINT `fk-prefers-updated_by` FOREIGN KEY IF NOT EXISTS (updated_by) REFERENCES user.users (id);
