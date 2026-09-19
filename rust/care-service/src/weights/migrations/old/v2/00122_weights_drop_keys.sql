BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'user' AND TABLE_NAME = 'users' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.weights DROP FOREIGN KEY IF EXISTS `fk-weights-created_by`, DROP FOREIGN KEY IF EXISTS `fk-weights-updated_by`;
    END IF;
END;
