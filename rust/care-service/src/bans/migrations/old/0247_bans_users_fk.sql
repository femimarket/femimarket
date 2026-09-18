BEGIN NOT ATOMIC
    ALTER TABLE care.bans DROP FOREIGN KEY IF EXISTS `fk-bans-staff1_id`;
    ALTER TABLE care.bans DROP FOREIGN KEY IF EXISTS `fk-bans-staff2_id`;
    ALTER TABLE care.bans DROP FOREIGN KEY IF EXISTS `fk-bans-created_by`;
    ALTER TABLE care.bans DROP FOREIGN KEY IF EXISTS `fk-bans-updated_by`;
    ALTER TABLE care.bans ADD CONSTRAINT `fk-bans-staff1_id` FOREIGN KEY IF NOT EXISTS `fk-bans-staff1_id` (staff1_id) REFERENCES user.users (id);
    ALTER TABLE care.bans ADD CONSTRAINT `fk-bans-staff2_id` FOREIGN KEY IF NOT EXISTS `fk-bans-staff2_id` (staff2_id) REFERENCES user.users (id);
    ALTER TABLE care.bans ADD CONSTRAINT `fk-bans-created_by` FOREIGN KEY IF NOT EXISTS `fk-bans-created_by` (created_by) REFERENCES user.users (id);
    ALTER TABLE care.bans ADD CONSTRAINT `fk-bans-updated_by` FOREIGN KEY IF NOT EXISTS `fk-bans-updated_by` (updated_by) REFERENCES user.users (id);
END;
