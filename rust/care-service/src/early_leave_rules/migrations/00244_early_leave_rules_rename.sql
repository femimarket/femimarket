BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'early_leave_rules' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.early_leave_rules_new
            MODIFY COLUMN shift_id INT NOT NULL,
            MODIFY COLUMN user_id INT NOT NULL,
            DROP COLUMN old_shift_id,
            DROP COLUMN old_user_id;
        DROP TABLE care.early_leave_rules;
        RENAME TABLE care.early_leave_rules_new TO care.early_leave_rules;
    END IF;
END;
