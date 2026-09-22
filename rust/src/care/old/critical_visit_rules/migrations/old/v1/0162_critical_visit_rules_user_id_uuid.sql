BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'critical_visit_rules' AND COLUMN_NAME = 'user_id' AND NOT (DATA_TYPE = 'uuid' AND IS_NULLABLE = 'NO')) THEN
        ALTER TABLE IF EXISTS care.critical_visit_rules MODIFY COLUMN user_id UUID NOT NULL;
    END IF;
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'critical_visit_rules' AND COLUMN_NAME = 'user_id') THEN
        ALTER TABLE IF EXISTS care.critical_visit_rules ADD CONSTRAINT `fk-critical_visit_rules-user_id` FOREIGN KEY IF NOT EXISTS `fk-critical_visit_rules-user_id` (user_id) REFERENCES care.users (id);
    END IF;
END;
