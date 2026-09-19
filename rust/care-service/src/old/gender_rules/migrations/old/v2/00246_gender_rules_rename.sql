BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'gender_rules' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.gender_rules_new
            MODIFY COLUMN user_id INT NOT NULL,
            DROP COLUMN old_user_id;
        DROP TABLE care.gender_rules;
        RENAME TABLE care.gender_rules_new TO care.gender_rules;
    END IF;
END;
