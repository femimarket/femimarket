BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'back_to_back_rules' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.back_to_back_rules_new
            MODIFY COLUMN shift1_id INT NOT NULL,
            MODIFY COLUMN shift2_id INT NOT NULL,
            MODIFY COLUMN user_id INT NOT NULL,
            DROP COLUMN old_shift1_id,
            DROP COLUMN old_shift2_id,
            DROP COLUMN old_user_id;
        DROP TABLE care.back_to_back_rules;
        RENAME TABLE care.back_to_back_rules_new TO care.back_to_back_rules;
    END IF;
END;
