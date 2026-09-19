BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'user' AND TABLE_NAME = 'users' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.holidays DROP FOREIGN KEY IF EXISTS `fk-holidays-created_by`, DROP FOREIGN KEY IF EXISTS `fk-holidays-staff_id`, DROP FOREIGN KEY IF EXISTS `fk-holidays-updated_by`;
    END IF;
END;
