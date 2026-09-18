ALTER TABLE care.shifts
    ADD CONSTRAINT `fk-shifts-created_by` FOREIGN KEY IF NOT EXISTS (created_by) REFERENCES user.users (id),
    ADD CONSTRAINT `fk-shifts-parent_id` FOREIGN KEY IF NOT EXISTS (parent_id) REFERENCES user.users (id),
    ADD CONSTRAINT `fk-shifts-service_user_id` FOREIGN KEY IF NOT EXISTS (service_user_id) REFERENCES user.users (id),
    ADD CONSTRAINT `fk-shifts-staff1_id` FOREIGN KEY IF NOT EXISTS (staff1_id) REFERENCES user.users (id),
    ADD CONSTRAINT `fk-shifts-staff2_id` FOREIGN KEY IF NOT EXISTS (staff2_id) REFERENCES user.users (id),
    ADD CONSTRAINT `fk-shifts-updated_by` FOREIGN KEY IF NOT EXISTS (updated_by) REFERENCES user.users (id);
