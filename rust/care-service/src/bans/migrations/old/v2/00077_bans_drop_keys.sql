BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'user' AND TABLE_NAME = 'users' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.bans DROP FOREIGN KEY IF EXISTS `fk-bans-created_by`, DROP FOREIGN KEY IF EXISTS `fk-bans-staff1_id`, DROP FOREIGN KEY IF EXISTS `fk-bans-staff2_id`, DROP FOREIGN KEY IF EXISTS `fk-bans-updated_by`;
    END IF;
END;
