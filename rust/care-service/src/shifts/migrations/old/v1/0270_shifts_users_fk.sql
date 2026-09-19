BEGIN NOT ATOMIC
    ALTER TABLE care.shifts DROP FOREIGN KEY IF EXISTS `fk-shifts-parent_id`;
    ALTER TABLE care.shifts DROP FOREIGN KEY IF EXISTS `fk-shifts-service_user_id`;
    ALTER TABLE care.shifts DROP FOREIGN KEY IF EXISTS `fk-shifts-staff1_id`;
    ALTER TABLE care.shifts DROP FOREIGN KEY IF EXISTS `fk-shifts-staff2_id`;
    ALTER TABLE care.shifts DROP FOREIGN KEY IF EXISTS `fk-shifts-created_by`;
    ALTER TABLE care.shifts DROP FOREIGN KEY IF EXISTS `fk-shifts-updated_by`;
    ALTER TABLE care.shifts ADD CONSTRAINT `fk-shifts-parent_id` FOREIGN KEY IF NOT EXISTS `fk-shifts-parent_id` (parent_id) REFERENCES user.users (id);
    ALTER TABLE care.shifts ADD CONSTRAINT `fk-shifts-service_user_id` FOREIGN KEY IF NOT EXISTS `fk-shifts-service_user_id` (service_user_id) REFERENCES user.users (id);
    ALTER TABLE care.shifts ADD CONSTRAINT `fk-shifts-staff1_id` FOREIGN KEY IF NOT EXISTS `fk-shifts-staff1_id` (staff1_id) REFERENCES user.users (id);
    ALTER TABLE care.shifts ADD CONSTRAINT `fk-shifts-staff2_id` FOREIGN KEY IF NOT EXISTS `fk-shifts-staff2_id` (staff2_id) REFERENCES user.users (id);
    ALTER TABLE care.shifts ADD CONSTRAINT `fk-shifts-created_by` FOREIGN KEY IF NOT EXISTS `fk-shifts-created_by` (created_by) REFERENCES user.users (id);
    ALTER TABLE care.shifts ADD CONSTRAINT `fk-shifts-updated_by` FOREIGN KEY IF NOT EXISTS `fk-shifts-updated_by` (updated_by) REFERENCES user.users (id);
END;
