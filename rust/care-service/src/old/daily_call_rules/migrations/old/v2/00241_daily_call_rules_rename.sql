BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'daily_call_rules' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.daily_call_rules_new
            MODIFY COLUMN user_id INT NOT NULL,
            DROP COLUMN old_user_id;
        DROP TABLE care.daily_call_rules;
        RENAME TABLE care.daily_call_rules_new TO care.daily_call_rules;
    END IF;
END;
