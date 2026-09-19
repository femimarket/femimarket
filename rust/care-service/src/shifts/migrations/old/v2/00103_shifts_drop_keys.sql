BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'user' AND TABLE_NAME = 'users' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.shifts DROP FOREIGN KEY IF EXISTS `fk-shifts-created_by`, DROP FOREIGN KEY IF EXISTS `fk-shifts-parent_id`, DROP FOREIGN KEY IF EXISTS `fk-shifts-service_user_id`, DROP FOREIGN KEY IF EXISTS `fk-shifts-staff1_id`, DROP FOREIGN KEY IF EXISTS `fk-shifts-staff2_id`, DROP FOREIGN KEY IF EXISTS `fk-shifts-updated_by`;
    END IF;
END;
