BEGIN NOT ATOMIC
    ALTER TABLE care.holidays DROP FOREIGN KEY IF EXISTS `fk-holidays-staff_id`;
    ALTER TABLE care.holidays DROP FOREIGN KEY IF EXISTS `fk-holidays-created_by`;
    ALTER TABLE care.holidays DROP FOREIGN KEY IF EXISTS `fk-holidays-updated_by`;
    ALTER TABLE care.holidays ADD CONSTRAINT `fk-holidays-staff_id` FOREIGN KEY IF NOT EXISTS `fk-holidays-staff_id` (staff_id) REFERENCES user.users (id);
    ALTER TABLE care.holidays ADD CONSTRAINT `fk-holidays-created_by` FOREIGN KEY IF NOT EXISTS `fk-holidays-created_by` (created_by) REFERENCES user.users (id);
    ALTER TABLE care.holidays ADD CONSTRAINT `fk-holidays-updated_by` FOREIGN KEY IF NOT EXISTS `fk-holidays-updated_by` (updated_by) REFERENCES user.users (id);
END;
