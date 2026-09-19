ALTER TABLE care.bans
    ADD CONSTRAINT `fk-bans-created_by` FOREIGN KEY IF NOT EXISTS (created_by) REFERENCES user.users (id),
    ADD CONSTRAINT `fk-bans-staff1_id` FOREIGN KEY IF NOT EXISTS (staff1_id) REFERENCES user.users (id),
    ADD CONSTRAINT `fk-bans-staff2_id` FOREIGN KEY IF NOT EXISTS (staff2_id) REFERENCES user.users (id),
    ADD CONSTRAINT `fk-bans-updated_by` FOREIGN KEY IF NOT EXISTS (updated_by) REFERENCES user.users (id);
