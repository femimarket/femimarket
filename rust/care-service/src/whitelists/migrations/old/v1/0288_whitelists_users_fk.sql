BEGIN NOT ATOMIC
    ALTER TABLE care.whitelists DROP FOREIGN KEY IF EXISTS `fk-whitelists-staff_id`;
    ALTER TABLE care.whitelists DROP FOREIGN KEY IF EXISTS `fk-whitelists-created_by`;
    ALTER TABLE care.whitelists DROP FOREIGN KEY IF EXISTS `fk-whitelists-updated_by`;
    ALTER TABLE care.whitelists ADD CONSTRAINT `fk-whitelists-staff_id` FOREIGN KEY IF NOT EXISTS `fk-whitelists-staff_id` (staff_id) REFERENCES user.users (id);
    ALTER TABLE care.whitelists ADD CONSTRAINT `fk-whitelists-created_by` FOREIGN KEY IF NOT EXISTS `fk-whitelists-created_by` (created_by) REFERENCES user.users (id);
    ALTER TABLE care.whitelists ADD CONSTRAINT `fk-whitelists-updated_by` FOREIGN KEY IF NOT EXISTS `fk-whitelists-updated_by` (updated_by) REFERENCES user.users (id);
END;
