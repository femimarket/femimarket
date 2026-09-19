BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'user' AND TABLE_NAME = 'users' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.critical_visit_rules DROP FOREIGN KEY IF EXISTS `fk-critical_visit_rules-user_id`;
    END IF;
END;
