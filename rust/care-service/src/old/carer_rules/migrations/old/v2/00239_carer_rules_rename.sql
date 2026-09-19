BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'carer_rules' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.carer_rules_new
            MODIFY COLUMN shift_id INT NOT NULL,
            MODIFY COLUMN user_id INT NOT NULL,
            DROP COLUMN old_shift_id,
            DROP COLUMN old_user_id;
        DROP TABLE care.carer_rules;
        RENAME TABLE care.carer_rules_new TO care.carer_rules;
    END IF;
END;
