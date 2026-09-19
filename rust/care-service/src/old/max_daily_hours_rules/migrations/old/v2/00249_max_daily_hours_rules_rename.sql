BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'max_daily_hours_rules' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.max_daily_hours_rules_new
            MODIFY COLUMN user_id INT NOT NULL,
            DROP COLUMN old_user_id;
        DROP TABLE care.max_daily_hours_rules;
        RENAME TABLE care.max_daily_hours_rules_new TO care.max_daily_hours_rules;
    END IF;
END;
