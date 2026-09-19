BEGIN NOT ATOMIC
    IF EXISTS (SELECT 1 FROM information_schema.COLUMNS WHERE TABLE_SCHEMA = 'care' AND TABLE_NAME = 'weight_penalty_uncovered_high_priority_multiplier' AND DATA_TYPE = 'uuid') THEN
        ALTER TABLE care.weight_penalty_uncovered_high_priority_multiplier_new
            MODIFY COLUMN user_id INT NOT NULL,
            DROP COLUMN old_user_id;
        DROP TABLE care.weight_penalty_uncovered_high_priority_multiplier;
        RENAME TABLE care.weight_penalty_uncovered_high_priority_multiplier_new TO care.weight_penalty_uncovered_high_priority_multiplier;
    END IF;
END;
