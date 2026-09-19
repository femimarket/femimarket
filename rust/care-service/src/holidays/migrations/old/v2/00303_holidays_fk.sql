ALTER TABLE care.holidays
    ADD CONSTRAINT `fk-holidays-created_by` FOREIGN KEY IF NOT EXISTS (created_by) REFERENCES user.users (id),
    ADD CONSTRAINT `fk-holidays-staff_id` FOREIGN KEY IF NOT EXISTS (staff_id) REFERENCES user.users (id),
    ADD CONSTRAINT `fk-holidays-updated_by` FOREIGN KEY IF NOT EXISTS (updated_by) REFERENCES user.users (id);
