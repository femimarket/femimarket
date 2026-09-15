BEGIN NOT ATOMIC
    ALTER TABLE care.prefers DROP FOREIGN KEY IF EXISTS `fk-prefers-staff_id`;
    ALTER TABLE care.prefers DROP FOREIGN KEY IF EXISTS `fk-prefers-created_by`;
    ALTER TABLE care.prefers DROP FOREIGN KEY IF EXISTS `fk-prefers-updated_by`;
    ALTER TABLE care.prefers ADD CONSTRAINT `fk-prefers-staff_id` FOREIGN KEY IF NOT EXISTS `fk-prefers-staff_id` (staff_id) REFERENCES user.users (id);
    ALTER TABLE care.prefers ADD CONSTRAINT `fk-prefers-created_by` FOREIGN KEY IF NOT EXISTS `fk-prefers-created_by` (created_by) REFERENCES user.users (id);
    ALTER TABLE care.prefers ADD CONSTRAINT `fk-prefers-updated_by` FOREIGN KEY IF NOT EXISTS `fk-prefers-updated_by` (updated_by) REFERENCES user.users (id);
END;
