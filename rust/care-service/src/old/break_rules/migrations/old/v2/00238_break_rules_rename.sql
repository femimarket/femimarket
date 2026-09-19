BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'break_rules' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.break_rules_new
            MODIFY COLUMN user_id INT NOT NULL,
            DROP COLUMN old_user_id;
        DROP TABLE care.break_rules;
        RENAME TABLE care.break_rules_new TO care.break_rules;
    END IF;
END;
