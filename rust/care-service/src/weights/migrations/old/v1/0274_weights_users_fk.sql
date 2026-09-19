BEGIN NOT ATOMIC
    ALTER TABLE care.weights DROP FOREIGN KEY IF EXISTS `fk-weights-created_by`;
    ALTER TABLE care.weights DROP FOREIGN KEY IF EXISTS `fk-weights-updated_by`;
    ALTER TABLE care.weights ADD CONSTRAINT `fk-weights-created_by` FOREIGN KEY IF NOT EXISTS `fk-weights-created_by` (created_by) REFERENCES user.users (id);
    ALTER TABLE care.weights ADD CONSTRAINT `fk-weights-updated_by` FOREIGN KEY IF NOT EXISTS `fk-weights-updated_by` (updated_by) REFERENCES user.users (id);
END;
