ALTER TABLE care.whitelists
    ADD CONSTRAINT `fk-whitelists-created_by` FOREIGN KEY IF NOT EXISTS (created_by) REFERENCES user.users (id),
    ADD CONSTRAINT `fk-whitelists-shift_id` FOREIGN KEY IF NOT EXISTS (shift_id) REFERENCES care.shifts (id),
    ADD CONSTRAINT `fk-whitelists-staff_id` FOREIGN KEY IF NOT EXISTS (staff_id) REFERENCES user.users (id),
    ADD CONSTRAINT `fk-whitelists-updated_by` FOREIGN KEY IF NOT EXISTS (updated_by) REFERENCES user.users (id);
