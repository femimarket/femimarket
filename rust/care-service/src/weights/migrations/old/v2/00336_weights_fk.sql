ALTER TABLE care.weights
    ADD CONSTRAINT `fk-weights-created_by` FOREIGN KEY IF NOT EXISTS (created_by) REFERENCES user.users (id),
    ADD CONSTRAINT `fk-weights-updated_by` FOREIGN KEY IF NOT EXISTS (updated_by) REFERENCES user.users (id);
