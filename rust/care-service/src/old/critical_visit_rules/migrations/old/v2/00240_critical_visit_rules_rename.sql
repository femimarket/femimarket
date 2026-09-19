BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'critical_visit_rules' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.critical_visit_rules_new
            MODIFY COLUMN user_id INT NOT NULL,
            DROP COLUMN old_user_id;
        DROP TABLE care.critical_visit_rules;
        RENAME TABLE care.critical_visit_rules_new TO care.critical_visit_rules;
    END IF;
END;
