BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'supervisions' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.supervisors DROP FOREIGN KEY IF EXISTS `1`, DROP FOREIGN KEY IF EXISTS `fk-supervisors-supervision_id`;
    END IF;
END;
