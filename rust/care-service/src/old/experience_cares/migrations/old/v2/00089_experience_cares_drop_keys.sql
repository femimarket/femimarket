BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'experience' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.experience_cares DROP FOREIGN KEY IF EXISTS `1`, DROP FOREIGN KEY IF EXISTS `fk-experience_cares-experience_id`;
    END IF;
END;
